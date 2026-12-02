//! Local HTTP server exposing an OpenAI-compatible `/v1` surface. Bound to
//! loopback by default — this proxy holds plaintext API keys and must never
//! listen on a public interface.

use crate::catalog::SharedCatalog;
use crate::keys::Store;
use crate::router::{Router, RouterError, UpstreamReply};
use crate::types::{ChatCompletionRequest, ErrorResponse, ModelsResponse};
use axum::{
    Json, Router as AxumRouter,
    body::Body,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub catalog: SharedCatalog,
    pub router: Arc<Router>,
    pub store: Arc<RwLock<Store>>,
}

pub fn build_router(state: AppState) -> AxumRouter {
    AxumRouter::new()
        .route("/v1/models", get(list_models))
        .route("/v1/chat/completions", post(chat_completions))
        .route("/v1/usage", get(usage_json))
        .route("/usage", get(usage_dashboard))
        .route("/health", get(health))
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}

fn json_error(status: StatusCode, err: ErrorResponse) -> Response {
    (status, Json(err)).into_response()
}

fn map_router_error(err: RouterError) -> Response {
    match err {
        RouterError::ModelNotFound(model) => json_error(
            StatusCode::NOT_FOUND,
            ErrorResponse::model_not_found(&model),
        ),
        RouterError::NoCredentials(model) => json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            ErrorResponse::new(format!(
                "no credentials configured for providers serving '{model}' — run `free-tokens keys add` or set the provider env var"
            )),
        ),
        RouterError::AllFailed(msg) => json_error(
            StatusCode::BAD_GATEWAY,
            ErrorResponse::new(format!("all upstream attempts failed: {msg}")),
        ),
    }
}

async fn usage_json() -> Json<crate::usage::UsageSummary> {
    Json(crate::usage::summary())
}

async fn usage_dashboard() -> Response {
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        include_str!("dashboard.html"),
    )
        .into_response()
}

async fn list_models(State(state): State<AppState>) -> Response {
    let data = state.catalog.models().await;
    Json(ModelsResponse {
        object: "list".into(),
        data,
    })
    .into_response()
}

async fn chat_completions(
    State(state): State<AppState>,
    body: Result<Json<ChatCompletionRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Json(req) = match body {
        Ok(b) => b,
        Err(e) => {
            return json_error(
                StatusCode::BAD_REQUEST,
                ErrorResponse::bad_request(e.body_text()),
            );
        }
    };

    let store = state.store.read().await;
    match state.router.chat_completions(&store, &req).await {
        Ok(UpstreamReply::Json { status, body }) => {
            let code = StatusCode::from_u16(status).unwrap_or(StatusCode::OK);
            (code, Json(body)).into_response()
        }
        Ok(UpstreamReply::Stream {
            status,
            content_type,
            body,
        }) => {
            let stream = body.map(|chunk| chunk.map_err(std::io::Error::other));
            let mut res = Response::new(Body::from_stream(stream));
            *res.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::OK);
            res.headers_mut().insert(
                header::CONTENT_TYPE,
                content_type
                    .parse()
                    .unwrap_or(header::HeaderValue::from_static("text/event-stream")),
            );
            res.headers_mut().insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("no-cache"),
            );
            res
        }
        Err(e) => map_router_error(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::keys::Store;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn test_app() -> AxumRouter {
        let dir = std::env::temp_dir().join(format!("ft-server-{}", std::process::id()));
        let store = Store::load_from(&dir.join("keys.json")).unwrap();
        let catalog = std::sync::Arc::new(Catalog::new());
        build_router(AppState {
            catalog: catalog.clone(),
            router: Arc::new(Router::new(catalog)),
            store: Arc::new(RwLock::new(store)),
        })
    }

    async fn body_string(res: Response) -> String {
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8_lossy(&bytes).to_string()
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let res = test_app()
            .await
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "ok");
    }

    #[tokio::test]
    async fn models_returns_empty_list() {
        let res = test_app()
            .await
            .oneshot(
                Request::builder()
                    .uri("/v1/models")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_string(res).await;
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["object"], "list");
        assert_eq!(v["data"], serde_json::json!([]));
    }

    #[tokio::test]
    async fn usage_dashboard_serves_html() {
        let res = test_app()
            .await
            .oneshot(
                Request::builder()
                    .uri("/usage")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn usage_json_returns_summary() {
        let res = test_app()
            .await
            .oneshot(
                Request::builder()
                    .uri("/v1/usage")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_string(res).await;
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(v.get("totals").is_some());
    }

    #[tokio::test]
    async fn chat_rejects_malformed_json() {
        let res = test_app()
            .await
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/chat/completions")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from("{not json"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        let body = body_string(res).await;
        assert!(body.contains("invalid_request_error"));
    }

    #[tokio::test]
    async fn chat_no_credentials_is_503() {
        // Catalog serves "groq-model" via groq, but the store has no keys —
        // and groq is not keyless -> NoCredentials -> 503.
        let dir = std::env::temp_dir().join(format!("ft-server-nc-{}", std::process::id()));
        let store = Store::load_from(&dir.join("keys.json")).unwrap();
        let catalog = std::sync::Arc::new(Catalog::new());
        *catalog.inner.write().await = vec![crate::types::ModelEntry {
            id: "groq-model".into(),
            owned_by: None,
            context_length: None,
            providers: std::collections::BTreeMap::from([(
                "groq".to_string(),
                crate::types::ProviderModelInfo {
                    key_label: None,
                    upstream_model: Some("upstream".into()),
                },
            )]),
        }];
        let app = build_router(AppState {
            catalog: catalog.clone(),
            router: Arc::new(Router::new(catalog)),
            store: Arc::new(RwLock::new(store)),
        });

        let payload = serde_json::json!({
            "model": "groq-model",
            "messages": [{"role": "user", "content": "hi"}]
        });
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/chat/completions")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn chat_unknown_model_is_404() {
        let payload = serde_json::json!({
            "model": "no-such-model",
            "messages": [{"role": "user", "content": "hi"}]
        });
        let res = test_app()
            .await
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/chat/completions")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        // Empty catalog -> model not found.
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let body = body_string(res).await;
        assert!(body.contains("model_not_found"));
    }
}
