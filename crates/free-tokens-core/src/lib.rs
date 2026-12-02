//! free.tokens core — provider registry, local key store, model catalog,
//! failover router, and the local OpenAI-compatible HTTP server.

pub mod catalog;
pub mod keys;
pub mod opencode;
pub mod paths;
pub mod providers;
pub mod router;
pub mod server;
pub mod types;
pub mod usage;
