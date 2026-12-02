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

pub fn ensure_data_dir() -> std::io::Result<()> {
    std::fs::create_dir_all(data_dir())
}
