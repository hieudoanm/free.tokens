//! Model catalog: the union of `/models` across every provider that has at
//! least one usable credential. Cached on disk with a TTL so `serve` starts
//! fast and `free-tokens models` works offline within the window.

use crate::keys::Store;
use crate::providers::{self, ProviderDef, ProviderId};
use crate::types::ModelEntry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;

pub const CACHE_TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheFile {
    fetched_at: u64,
    models: Vec<ModelEntry>,
}

#[derive(Debug)]
pub struct Catalog {
    http: reqwest::Client,
    cache_path: std::path::PathBuf,
    inner: RwLock<Vec<ModelEntry>>,
}

/// A credential the router can use: either a stored key or an env-provided
/// one. `store_id` is None for env keys.
#[derive(Debug, Clone)]
pub struct Credential {
    pub provider: ProviderId,
    pub key: String,
    pub label: Option<String>,
    pub store_id: Option<String>,
}

impl Default for Catalog {
    fn default() -> Self {
        Self::new()
    }
}

impl Catalog {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
            cache_path: crate::paths::catalog_cache_path(),
            inner: RwLock::new(Vec::new()),
        }
    }

    /// All usable credentials: stored keys plus env vars, deduplicated.
    pub fn credentials(store: &Store) -> Vec<Credential> {
        let mut creds = Vec::new();
        for def in providers::all() {
            for k in store.for_provider(def.id) {
                creds.push(Credential {
                    provider: def.id,
                    key: k.key.clone(),
                    label: k.label.clone(),
                    store_id: Some(k.id.clone()),
                });
            }
            for var in std::iter::once(def.env_key).chain(def.env_aliases.iter().copied()) {
                if let Ok(env_key) = std::env::var(var) {
                    if !env_key.trim().is_empty() {
                        creds.push(Credential {
                            provider: def.id,
                            key: env_key.trim().to_string(),
                            label: Some(format!("env:{var}")),
                            store_id: None,
                        });
                        break;
                    }
                }
            }
        }
        creds
    }

    /// Providers that accept keyless access (seed tier).
    pub fn keyless_providers() -> Vec<ProviderId> {
        vec![ProviderId::Pollinations]
    }

    async fn fetch_provider_models(
        &self,
        def: &ProviderDef,
        cred: Option<&Credential>,
    ) -> Result<Vec<(String, Option<u64>)>, String> {
        let url = format!("{}/models", def.base_url.trim_end_matches('/'));
        let mut req = self.http.get(&url).timeout(def.timeout);
        for (k, v) in def.extra_headers {
            req = req.header(*k, *v);
        }
        // Pollinations serves /models without auth; a missing/invalid key
        // must not hide its catalog — send the key only when we have one.
        if let Some(c) = cred {
            if c.provider == def.id {
                req = req.bearer_auth(&c.key);
            }
        }
        let res = req.send().await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("HTTP {}", res.status()));
        }
        let body: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        if let Some(data) = body.get("data").and_then(|d| d.as_array()) {
            for m in data {
                if let Some(id) = m.get("id").and_then(|i| i.as_str()) {
                    let ctx = m
                        .pointer("/context_length")
                        .or_else(|| m.pointer("/top_provider/context_length"))
                        .and_then(|v| v.as_u64());
                    out.push((id.to_string(), ctx));
                }
            }
        }
        Ok(out)
    }

    /// Refresh the catalog from all reachable providers. Individual provider
    /// failures are skipped, not fatal.
    pub async fn refresh(&self, store: &Store) -> usize {
        let creds = Self::credentials(store);
        let mut by_model: BTreeMap<String, ModelEntry> = BTreeMap::new();

        for def in providers::all() {
            // Try each credential; first success wins for catalog purposes.
            let provider_creds: Vec<&Credential> =
                creds.iter().filter(|c| c.provider == def.id).collect();
            let attempts: Vec<Option<&Credential>> = if provider_creds.is_empty() {
                if Self::keyless_providers().contains(&def.id) {
                    vec![None]
                } else {
                    vec![]
                }
            } else {
                provider_creds.iter().map(|c| Some(*c)).collect()
            };

            for cred in attempts {
                match self.fetch_provider_models(def, cred).await {
                    Ok(models) => {
                        for (id, ctx) in models {
                            // Google prefixes every id with `models/` — strip
                            // it for the public catalog id; upstream_model
                            // keeps the real upstream id.
                            let display = if def.id == ProviderId::Google {
                                id.strip_prefix("models/")
                                    .map(str::to_string)
                                    .unwrap_or_else(|| id.clone())
                            } else {
                                id.clone()
                            };
                            let entry =
                                by_model
                                    .entry(display.clone())
                                    .or_insert_with(|| ModelEntry {
                                        id: display.clone(),
                                        owned_by: Some(def.name.to_string()),
                                        context_length: ctx,
                                        providers: BTreeMap::new(),
                                    });
                            if entry.context_length.is_none() {
                                entry.context_length = ctx;
                            }
                            entry.providers.insert(
                                def.id.as_str().to_string(),
                                crate::types::ProviderModelInfo {
                                    key_label: cred.and_then(|c| c.label.clone()),
                                    upstream_model: Some(id),
                                },
                            );
                        }
                        break;
                    }
                    Err(_) => continue,
                }
            }
        }

        let models: Vec<ModelEntry> = by_model.into_values().collect();
        let count = models.len();
        let _ = self.save_cache(&models);
        *self.inner.write().await = models;
        count
    }

    fn save_cache(&self, models: &[ModelEntry]) -> std::io::Result<()> {
        if let Some(dir) = self.cache_path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = CacheFile {
            fetched_at: now_secs(),
            models: models.to_vec(),
        };
        std::fs::write(
            &self.cache_path,
            serde_json::to_string(&file).unwrap_or_default(),
        )
    }

    pub async fn load_cache(&self) -> bool {
        let Ok(text) = std::fs::read_to_string(&self.cache_path) else {
            return false;
        };
        let Ok(file) = serde_json::from_str::<CacheFile>(&text) else {
            return false;
        };
        let fresh = now_secs().saturating_sub(file.fetched_at) < CACHE_TTL.as_secs();
        if fresh {
            *self.inner.write().await = file.models;
        }
        fresh
    }

    pub async fn models(&self) -> Vec<ModelEntry> {
        self.inner.read().await.clone()
    }

    /// Providers able to serve `model`, in deterministic order.
    pub async fn providers_for(&self, model: &str) -> Vec<(ProviderId, String)> {
        self.inner
            .read()
            .await
            .iter()
            .find(|m| m.id == model)
            .map(|m| {
                m.providers
                    .iter()
                    .filter_map(|(pid, info)| {
                        ProviderId::parse(pid).map(|pid| {
                            (
                                pid,
                                info.upstream_model.clone().unwrap_or_else(|| m.id.clone()),
                            )
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Shared catalog handle used by the server and CLI.
pub type SharedCatalog = Arc<Catalog>;
