//! Local API-key store. Keys live in `keys.json` under the data dir with
//! owner-only permissions (0600 on Unix). Plaintext for now — an encrypted
//! store (OS keychain or age) is a deliberate later step, same as
//! freellmapi's crypto module.

use crate::paths;
use crate::providers::ProviderId;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    /// Stable id: `<provider>-<n>`, assigned on insert.
    pub id: String,
    pub provider: ProviderId,
    pub key: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Consecutive upstream failures; reset on success. Drives auto-disable.
    #[serde(default)]
    pub failures: u32,
    #[serde(default)]
    pub added_at: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct KeyStore {
    #[serde(default)]
    pub keys: Vec<ApiKey>,
}

#[derive(Debug, thiserror::Error)]
pub enum KeyStoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("key not found: {0}")]
    NotFound(String),
}

pub struct Store {
    path: std::path::PathBuf,
    inner: KeyStore,
}

impl Store {
    pub fn load() -> Result<Self, KeyStoreError> {
        Self::load_from(&paths::keys_path())
    }

    pub fn load_from(path: &Path) -> Result<Self, KeyStoreError> {
        let inner = match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => KeyStore::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            path: path.to_path_buf(),
            inner,
        })
    }

    pub fn save(&self) -> Result<(), KeyStoreError> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(&self.inner)?;
        std::fs::write(&self.path, text)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn add(
        &mut self,
        provider: ProviderId,
        key: impl Into<String>,
        label: Option<String>,
    ) -> ApiKey {
        let n = self
            .inner
            .keys
            .iter()
            .filter(|k| k.provider == provider)
            .count()
            + 1;
        let record = ApiKey {
            id: format!("{}-{}", provider.as_str(), n),
            provider,
            key: key.into(),
            label,
            enabled: true,
            failures: 0,
            added_at: chrono_free_now(),
        };
        self.inner.keys.push(record.clone());
        record
    }

    pub fn remove(&mut self, id: &str) -> Result<ApiKey, KeyStoreError> {
        let pos = self
            .inner
            .keys
            .iter()
            .position(|k| k.id == id)
            .ok_or_else(|| KeyStoreError::NotFound(id.into()))?;
        Ok(self.inner.keys.remove(pos))
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut ApiKey> {
        self.inner.keys.iter_mut().find(|k| k.id == id)
    }

    pub fn all(&self) -> &[ApiKey] {
        &self.inner.keys
    }

    /// Enabled keys for a provider, optionally including env-provided keys
    /// resolved by the caller.
    pub fn for_provider(&self, provider: ProviderId) -> Vec<&ApiKey> {
        self.inner
            .keys
            .iter()
            .filter(|k| k.provider == provider && k.enabled)
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.keys.is_empty()
    }
}

fn chrono_free_now() -> String {
    // No chrono dep: seconds since epoch is enough for ordering/debugging.
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::ProviderId;

    #[test]
    fn add_list_remove_roundtrip() {
        let dir = std::env::temp_dir().join(format!("ft-keys-{}", std::process::id()));
        let path = dir.join("keys.json");
        let mut store = Store::load_from(&path).unwrap();
        store.add(ProviderId::Groq, "gsk-test", Some("main".into()));
        store.add(ProviderId::Groq, "gsk-test2", None);
        store.save().unwrap();

        let mut loaded = Store::load_from(&path).unwrap();
        assert_eq!(loaded.all().len(), 2);
        assert_eq!(loaded.for_provider(ProviderId::Groq).len(), 2);
        assert!(loaded.for_provider(ProviderId::Cerebras).is_empty());

        let removed = loaded.remove("nonexistent").unwrap_err();
        assert!(matches!(removed, KeyStoreError::NotFound(_)));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
