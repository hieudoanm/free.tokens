# Operations — free.tokens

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
