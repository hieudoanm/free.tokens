//! Local paths for config, data, and state. Follows XDG conventions via
//! `dirs`: `~/.config/free-tokens` for settings, `~/.local/share/free-tokens`
//! for the key store and caches.

use std::path::PathBuf;

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("free-tokens")
}

pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("free-tokens")
}

pub fn keys_path() -> PathBuf {
    data_dir().join("keys.json")
}

pub fn catalog_cache_path() -> PathBuf {
    data_dir().join("catalog-cache.json")
}

pub fn usage_ledger_path() -> PathBuf {
    data_dir().join("usage.jsonl")
}

pub fn quotas_path() -> PathBuf {
    config_dir().join("quotas.json")
}

pub fn ensure_config_dir() -> std::io::Result<()> {
    std::fs::create_dir_all(config_dir())
}

pub fn ensure_data_dir() -> std::io::Result<()> {
    std::fs::create_dir_all(data_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_have_expected_shape() {
        assert!(keys_path().ends_with("free-tokens/keys.json"));
        assert!(catalog_cache_path().ends_with("free-tokens/catalog-cache.json"));
        assert!(usage_ledger_path().ends_with("free-tokens/usage.jsonl"));
        assert!(quotas_path().ends_with("free-tokens/quotas.json"));
    }

    #[test]
    fn ensure_dirs_creates_them() {
        // Idempotent — calling twice must succeed.
        ensure_config_dir().unwrap();
        ensure_data_dir().unwrap();
        assert!(config_dir().is_dir());
        assert!(data_dir().is_dir());
    }
}
