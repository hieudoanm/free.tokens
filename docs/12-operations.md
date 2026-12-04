# 12 — Operations

See [`04-architecture.md`](04-architecture.md) for the crate map.

- **Loopback invariant:** the server holds plaintext API keys — never
  bind a public interface; keep the loopback default.
- **Provider additions:** append `ProviderDef` to `REGISTRY`; only
  OpenAI-wire providers belong there — other dialects need dedicated
  adapters.
- **Key hygiene:** keys stay local; only sent to their own provider.
- **opencode placeholder:** `LOCAL_API_KEY = "free-tokens-local"` is
  intentional — the local server ignores auth.
- **Rollback:** keys/config are user-local; CLI releases immutable.

---

## Build & test

```bash
cargo build --workspace        # crates/
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

## Run

```bash
cargo run -p free-tokens-cli -- serve     # local /v1 proxy
cargo run -p free-tokens-cli -- keys …    # manage provider keys
cargo run -p free-tokens-cli -- models    # list catalog models
```

## Adding a provider

Append a `ProviderDef` to `REGISTRY` in
`crates/free-tokens-core/src/providers.rs` — OpenAI wire format only;
other dialects need a dedicated adapter.

## Debugging

- Upstream failures: check provider key (`keys`) and model name
  (`models`); router failover logs show which provider errored.
- Connectivity: confirm the server bound loopback and the client points
  at `http://localhost:<port>/v1`.
