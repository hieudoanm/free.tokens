# 04 — Architecture

See [`architecture.md`](architecture.md) for details.

- **`crates/free-tokens-core`** — all logic:
  - `providers.rs` — static `REGISTRY` of `ProviderDef`s (OpenAI wire
    format); non-OpenAI dialects need dedicated adapters.
  - `keys.rs` — local API key `Store`.
  - `catalog.rs` — model `Catalog` (`SharedCatalog`).
  - `router.rs` — failover `Router` → `UpstreamReply`.
  - `server.rs` — axum `/v1` server (loopback default).
  - `opencode.rs` — opencode provider/auth generator.
  - `paths.rs`, `types.rs` — dirs + wire types.
- **`crates/free-tokens-cli`** — thin clap binary: `serve`, `keys`,
  `models`, opencode commands.
- **`packages/landing`** — site (planned).

## Request flow

```
OpenAI client ──► axum /v1 (loopback)
                      │ ChatCompletionRequest
                      ▼
              router (failover) ──► provider upstream (OpenAI format)
                      │ upstream API key from keys::Store
                      ▼
              streamed ChatCompletionResponse
```
