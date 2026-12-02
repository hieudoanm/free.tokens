# Contributing

## Ground rules

- Keep every commit runnable: `cargo build --workspace` must pass.
- `cargo test --workspace`, `cargo clippy --workspace --all-targets --
  -D warnings`, and `cargo fmt --all -- --check` must be clean.
- Minimal diffs — no unrelated formatting churn.

## Adding a provider

Append a `ProviderDef` to `REGISTRY` in
`crates/free-tokens-core/src/providers.rs`. Only providers that natively
speak OpenAI Chat Completions + `/models` belong in the registry — other
dialects need a dedicated adapter. Verify the base URL and free-tier terms
against the provider's current docs before merging.

## Security

- Keys live only in `~/.local/share/free-tokens/keys.json` (0600). Never
  log, print, or commit key material.
- The server binds loopback only — do not add a public-bind option without
  an auth layer.
