# Architecture — free.tokens

## Crates

| Crate               | Role                                              |
| ------------------- | ------------------------------------------------- |
| `free-tokens-core`  | providers, keys, catalog, router, server, opencode, paths, types |
| `free-tokens-cli`   | `free-tokens` binary (clap, thin)                 |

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
