# 12 — Operations

See [`architecture.md`](architecture.md) for the crate map.

- **Loopback invariant:** the server holds plaintext API keys — never
  bind a public interface; keep the loopback default.
- **Provider additions:** append `ProviderDef` to `REGISTRY`; only
  OpenAI-wire providers belong there — other dialects need dedicated
  adapters.
- **Key hygiene:** keys stay local; only sent to their own provider.
- **opencode placeholder:** `LOCAL_API_KEY = "free-tokens-local"` is
  intentional — the local server ignores auth.
- **Rollback:** keys/config are user-local; CLI releases immutable.
