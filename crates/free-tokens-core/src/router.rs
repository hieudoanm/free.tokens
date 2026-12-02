//! Failover router: turns a local `/v1/chat/completions` request into one or
//! more upstream attempts across providers and credentials. A credential is
//! benched in-memory on retryable failures (429/5xx/auth) so the next request
//! skips it; successes clear the bench.

use crate::catalog::{Catalog, Credential};
use crate::keys::Store;
use crate::providers::{self, ProviderDef};
use crate::types::ChatCompletionRequest;
use futures_util::Stream;
use serde_json::Value;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a credential is benched after a failure, keyed by provider+key
/// hash (never the raw key).
#[derive(Debug, Clone)]
struct Bench {
    until: Instant,
    #[allow(dead_code)]
    reason: String,
}

pub enum UpstreamReply {
    Json {
        status: u16,
        body: Value,
    },
    Stream {
        status: u16,
        content_type: String,
        body: Pin<Box<dyn Stream<Item = Result<bytes::Bytes, reqwest::Error>> + Send>>,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum RouterError {
    #[error("no provider serves model '{0}'")]
    ModelNotFound(String),
    #[error("no credentials configured for any provider serving '{0}'")]
    NoCredentials(String),
    #[error("all upstream attempts failed: {0}")]
    AllFailed(String),
}

pub struct Router {
    http: reqwest::Client,
    catalog: crate::catalog::SharedCatalog,
    benches: Mutex<HashMap<String, Bench>>,
}

impl Router {
    pub fn new(catalog: crate::catalog::SharedCatalog) -> Self {
        Self {
            http: reqwest::Client::new(),
            catalog,
            benches: Mutex::new(HashMap::new()),
        }
    }

    fn bench_key(cred: &Credential) -> String {
        // Hash-ish fingerprint without pulling a crypto dep: provider + len +
        // first/last 4 chars is enough to distinguish store keys locally.
        let k = &cred.key;
        let fingerprint = if k.len() > 8 {
            format!("{}…{}", &k[..4], &k[k.len() - 4..])
        } else {
            "*".repeat(k.len())
        };
        format!("{}:{}", cred.provider.as_str(), fingerprint)
    }

    fn is_benched(&self, cred: &Credential) -> bool {
        let map = self.benches.lock().unwrap();
        map.get(&Self::bench_key(cred))
            .map(|b| b.until > Instant::now())
            .unwrap_or(false)
    }

    fn bench(&self, cred: &Credential, duration: Duration, reason: impl Into<String>) {
        let mut map = self.benches.lock().unwrap();
        map.insert(
            Self::bench_key(cred),
            Bench {
                until: Instant::now() + duration,
                reason: reason.into(),
            },
        );
    }

    fn unbench(&self, cred: &Credential) {
        let mut map = self.benches.lock().unwrap();
        map.remove(&Self::bench_key(cred));
    }

    /// Candidate credentials for `model`, ordered: catalog provider order,
    /// skipping benched credentials. Env-only providers with no stored key
    /// still work when the env var is set (credentials() covers that).
    pub async fn candidates(
        &self,
        store: &Store,
        model: &str,
    ) -> Vec<(ProviderDef, Credential, String)> {
        let providers_for = self.catalog.providers_for(model).await;
        if providers_for.is_empty() {
            // Model unknown to the catalog — try every credentialed provider
            // anyway? No: upstream would 404 anyway. Return empty so the
            // caller reports model_not_found.
            return Vec::new();
        }
        let creds = Catalog::credentials(store);
        let mut out = Vec::new();
        for (pid, upstream_model) in providers_for {
            let def = providers::get(pid);
            for cred in creds
                .iter()
                .filter(|c| c.provider == pid && !self.is_benched(c))
            {
                out.push((def.clone(), cred.clone(), upstream_model.clone()));
            }
            // Keyless providers need no credential.
            if Catalog::keyless_providers().contains(&pid) {
                out.push((
                    def.clone(),
                    Credential {
                        provider: pid,
                        key: String::new(),
                        label: Some("keyless".into()),
                        store_id: None,
                    },
                    upstream_model.clone(),
                ));
            }
        }
        out
    }

    /// Attempt the chat completion across candidates until one succeeds.
    pub async fn chat_completions(
        &self,
        store: &Store,
        req: &ChatCompletionRequest,
    ) -> Result<UpstreamReply, RouterError> {
        let candidates = self.candidates(store, &req.model).await;
        if candidates.is_empty() {
            let any_provider = !self.catalog.providers_for(&req.model).await.is_empty();
            return Err(if any_provider {
                RouterError::NoCredentials(req.model.clone())
            } else {
                RouterError::ModelNotFound(req.model.clone())
            });
        }

        let mut last_err = String::new();
        for (def, cred, upstream_model) in &candidates {
            match self.attempt(def, cred, upstream_model, req).await {
                Ok(reply) => {
                    self.unbench(cred);
                    self.record_usage(def, cred, upstream_model, req, &reply);
                    return Ok(reply);
                }
                Err(AttemptError::Fatal(status, body)) => {
                    last_err = format!("{}: HTTP {} {}", def.id.as_str(), status, body);
                    // 4xx other than 429 usually means this provider can't
                    // serve the request — don't bench the key, just move on.
                }
                Err(AttemptError::Retryable(status, body)) => {
                    last_err = format!("{}: HTTP {} {}", def.id.as_str(), status, body);
                    let cooldown = if status == 429 {
                        Duration::from_secs(60)
                    } else {
                        Duration::from_secs(30)
                    };
                    self.bench(cred, cooldown, format!("HTTP {status}"));
                }
                Err(AttemptError::Transport(e)) => {
                    last_err = format!("{}: {e}", def.id.as_str());
                    self.bench(cred, Duration::from_secs(30), "transport");
                }
            }
        }
        Err(RouterError::AllFailed(last_err))
    }

    /// Append the served request to the local usage ledger. Token counts come
    /// from the JSON body; streams record the request with unknown usage
    /// (providers only emit it when `stream_options.include_usage` is set).
    fn record_usage(
        &self,
        def: &ProviderDef,
        cred: &Credential,
        upstream_model: &str,
        req: &ChatCompletionRequest,
        reply: &UpstreamReply,
    ) {
        let (status, body) = match reply {
            UpstreamReply::Json { status, body } => (*status, Some(body)),
            UpstreamReply::Stream { status, .. } => (*status, None),
        };
        crate::usage::record(crate::usage::record_for(
            def.id.as_str(),
            &req.model,
            upstream_model,
            cred.label.as_deref(),
            req.stream.unwrap_or(false),
            status,
            body,
        ));
    }

    async fn attempt(
        &self,
        def: &ProviderDef,
        cred: &Credential,
        upstream_model: &str,
        req: &ChatCompletionRequest,
    ) -> Result<UpstreamReply, AttemptError> {
        let url = format!("{}/chat/completions", def.base_url.trim_end_matches('/'));

        // Rebuild the request body with the upstream model id; everything
        // else (messages, tools, sampling params) passes through.
        let mut body =
            serde_json::to_value(req).map_err(|e| AttemptError::Fatal(0, e.to_string()))?;
        if let Some(obj) = body.as_object_mut() {
            obj.insert("model".into(), Value::from(upstream_model));
        }

        let mut rb = self
            .http
            .post(&url)
            .timeout(def.timeout)
            .header("Content-Type", "application/json");
        for (k, v) in def.extra_headers {
            rb = rb.header(*k, *v);
        }
        // Keyless providers (e.g. Pollinations seed tier) get no auth header.
        if !cred.key.is_empty() {
            rb = rb.bearer_auth(&cred.key);
        }
        let res = rb
            .json(&body)
            .send()
            .await
            .map_err(|e| AttemptError::Transport(e.to_string()))?;

        let status = res.status().as_u16();
        let is_stream = req.stream.unwrap_or(false);

        if res.status().is_success() {
            if is_stream {
                let content_type = res
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("text/event-stream")
                    .to_string();
                Ok(UpstreamReply::Stream {
                    status,
                    content_type,
                    body: Box::pin(res.bytes_stream()),
                })
            } else {
                let json: Value = res
                    .json()
                    .await
                    .map_err(|e| AttemptError::Transport(e.to_string()))?;
                Ok(UpstreamReply::Json { status, body: json })
            }
        } else {
            let retry_after = res
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .map(Duration::from_secs);
            let text = res.text().await.unwrap_or_default();
            let truncated: String = text.chars().take(500).collect();
            let err = AttemptError::from_status(status, retry_after, truncated);
            Err(err)
        }
    }
}

enum AttemptError {
    /// Caller should move to the next candidate without benching.
    Fatal(u16, String),
    /// Rate-limit/server error — bench the credential.
    Retryable(u16, String),
    Transport(String),
}

impl AttemptError {
    fn from_status(status: u16, _retry_after: Option<Duration>, body: String) -> Self {
        match status {
            401 | 403 => AttemptError::Fatal(status, body),
            429 | 500..=599 => AttemptError::Retryable(status, body),
            _ => AttemptError::Fatal(status, body),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::ProviderId;
    use std::sync::Arc;

    #[test]
    fn bench_key_does_not_leak_secret() {
        let cred = Credential {
            provider: ProviderId::Groq,
            key: "gsk_abcdefghijklmnop".into(),
            label: None,
            store_id: None,
        };
        let k = Router::bench_key(&cred);
        assert!(!k.contains("abcdefghijklmnop"));
        assert!(k.contains("groq"));
    }

    #[test]
    fn bench_key_distinguishes_short_keys() {
        let short = Credential {
            provider: ProviderId::Groq,
            key: "abc".into(),
            label: None,
            store_id: None,
        };
        let k = Router::bench_key(&short);
        // Short keys are fully masked — never echoed even partially.
        assert!(!k.contains("abc"));
        assert!(k.contains("***"));
    }

    #[test]
    fn attempt_error_classification() {
        // Auth/client errors move on without benching.
        for status in [400u16, 401, 403, 404, 422] {
            assert!(matches!(
                AttemptError::from_status(status, None, "err".into()),
                AttemptError::Fatal(s, _) if s == status
            ));
        }
        // Rate limits and server errors bench the credential.
        for status in [429u16, 500, 502, 503, 599] {
            assert!(matches!(
                AttemptError::from_status(status, None, "err".into()),
                AttemptError::Retryable(s, _) if s == status
            ));
        }
    }

    #[test]
    fn bench_skips_and_unbench_restores() {
        let router = Router::new(Arc::new(crate::catalog::Catalog::new()));
        let cred = Credential {
            provider: ProviderId::Groq,
            key: "gsk_benchme".into(),
            label: None,
            store_id: None,
        };
        assert!(!router.is_benched(&cred));
        router.bench(&cred, Duration::from_secs(60), "HTTP 429");
        assert!(router.is_benched(&cred));
        router.unbench(&cred);
        assert!(!router.is_benched(&cred));
    }
}
