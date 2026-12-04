# 04 — Architecture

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

---

## Crates

| Crate              | Role                                                             |
| ------------------ | ---------------------------------------------------------------- |
| `free-tokens-core` | providers, keys, catalog, router, server, opencode, paths, types |
| `free-tokens-cli`  | `free-tokens` binary (clap, thin)                                |

## Request flow

```
OpenAI client ──► axum /v1 (loopback)
   ChatCompletionRequest
        │ router (failover across providers)
        ▼
   provider upstream — OpenAI Chat Completions wire format
        │ key from keys::Store
        ▼
   streamed response back to client
```

## Key decisions

- **OpenAI wire format everywhere** — one HTTP path covers the whole
  provider catalog; non-OpenAI dialects get dedicated adapters, never
  faked.
- **Loopback-only** — the proxy holds plaintext keys; it must never
  listen publicly.
- **Local key store** — keys persist under user dirs (`paths.rs`),
  sent only to their provider.
- **opencode as a client** — generated config + placeholder auth key;
  the proxy itself ignores auth.
- **Thin CLI** — all logic in `free-tokens-core`.
