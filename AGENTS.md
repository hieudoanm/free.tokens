# AGENTS.md — free.tokens

Local OpenAI-compatible proxy aggregating free-tier LLM providers, written in
Rust. Inspired by freellmapi; local-first scope — no server deployment, no
web UI yet.

## Structure

- `crates/free-tokens-core/` — library: `providers.rs` (static registry of
  OpenAI-compatible providers), `keys.rs` (JSON key store, 0600),
  `catalog.rs` (union of upstream `/models`, 15-min disk cache),
  `router.rs` (failover across credentials, in-memory benches),
  `server.rs` (axum `/v1/models`, `/v1/chat/completions`, `/v1/usage`,
  `/usage` dashboard, `/health`), `opencode.rs` (opencode.json + auth.json
  generation), `paths.rs` (XDG dirs), `usage.rs` (JSONL usage ledger +
  per-provider quotas + summaries), `dashboard.html` (embedded dashboard)
- `crates/free-tokens-cli/` — `free-tokens` binary (clap): `serve`, `keys`,
  `models`, `providers`, `setup` (alias `opencode`), `doctor`, `tui`
  (ratatui chat client over the in-process router — `src/tui/`)
- `packages/landing/` — Next.js 16 static-export site → GitHub Pages
  (`https://hieudoanm.github.io/free.tokens/`, basePath `/free.tokens`);
  pnpm 12 + Node 26 + Turborepo workspace (see `pnpm-workspace.yaml`)

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
make serve        # proxy on :8787
make setup        # write opencode config

pnpm install && pnpm build   # turbo build → packages/landing/out/
```

## Conventions

- Loopback only — the proxy holds plaintext keys; never bind a public
  interface by default.
- Provider registry entries must speak OpenAI Chat Completions + `/models`
  natively. Non-OpenAI dialects (Gemini native, AI Horde async) need a
  dedicated adapter, not a registry entry.
- Key material never appears in logs, errors, or `bench_key` fingerprints.
- opencode's config schema is strict: `provider.<id>.options.apiKey` must be
  a string or absent — `null` gets the whole provider skipped.
- `models/` prefix stripping for Google happens in `catalog.rs` —
  `upstream_model` preserves the real upstream id.

## Validation

`cargo test --workspace` + clippy `-D warnings` + `cargo fmt --check` clean.
