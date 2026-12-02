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
