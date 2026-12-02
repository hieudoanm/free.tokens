# AGENTS.md — crates/free-tokens-cli (`free-tokens`)

The `free-tokens` binary (clap): `serve`, `keys`, `models`, `providers`,
`setup` (alias `opencode`), `doctor`, `usage`, `quota`, `tui` (ratatui chat client over the
in-process router — `src/tui/`). Thin CLI layer over `free-tokens-core`.

## Commands

```bash
cargo run -p free-tokens-cli -- --help
cargo run -p free-tokens-cli -- serve   # proxy on :8787 (make serve)
cargo test -p free-tokens-cli
```

## Conventions

- CLI owns argument parsing and I/O; provider/router logic stays in core.
- `setup`/`opencode` write user config files — always show what will be
  written before overwriting.

## Validation

`cargo test -p free-tokens-cli`; `make serve` smoke-run from repo root.
