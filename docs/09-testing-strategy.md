# 09 — Testing Strategy

- **Rust tests** — `cargo test --workspace`; unit tests per module
  (registry, keys, router, server handlers).
- **Wire compatibility** — request/response types must stay
  OpenAI-compatible.
- **Loopback safety** — tests assert the server binds localhost.
- **Gates** — clippy `-D warnings`, fmt clean.
- **Acceptance:** `cargo test --workspace` green; `free-tokens serve`
  answers `/v1/models` on loopback.
