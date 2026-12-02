# AGENTS.md — crates/free-tokens-core (`free-tokens-core`)

Library for the local OpenAI-compatible LLM proxy: `providers.rs` (static
registry of OpenAI-compatible providers), `keys.rs` (JSON key store, 0600),
`catalog.rs` (union of upstream `/models`, 15-min disk cache), `router.rs`
(failover across credentials, in-memory benches), `server.rs` (axum
`/v1/models`, `/v1/chat/completions`, `/health`), `opencode.rs` (opencode.json

- auth.json generation), `paths.rs` (XDG dirs), `types.rs`, `usage.rs` (JSONL ledger + quotas), `dashboard.html`.

## Commands

```bash
cargo test -p free-tokens-core
cargo clippy -p free-tokens-core --all-targets -- -D warnings
```

## Conventions

- Loopback only — the proxy holds plaintext keys; never bind a public
  interface by default.
- Provider registry entries must speak OpenAI Chat Completions + `/models`
  natively. Non-OpenAI dialects need a dedicated adapter, not a registry entry.
- Key material never appears in logs, errors, or `bench_key` fingerprints.
- opencode's config schema is strict: `provider.<id>.options.apiKey` must be
  a string or absent — `null` gets the whole provider skipped.
- `models/` prefix stripping for Google happens in `catalog.rs` —
  `upstream_model` preserves the real upstream id.

## Validation

`cargo test -p free-tokens-core`; workspace clippy `-D warnings` + fmt clean.
