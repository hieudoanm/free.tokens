# free.tokens

A local, open-source proxy that aggregates **free-tier LLM providers** behind
a single OpenAI-compatible `/v1` endpoint — inspired by
[freellmapi](https://github.com/tashfeenahmed/freellmapi), rebuilt in Rust
for local-first use. Point opencode, curl, or any OpenAI-compatible client
at `http://127.0.0.1:8787/v1` and get smart routing + failover across
providers for free.

- **Local-first** — keys stay in `~/.local/share/free-tokens/keys.json`
  (mode 0600), the server binds to loopback only, nothing phones home.
- **Provider registry** — 13 OpenAI-compatible free-tier providers
  (Google AI Studio, Groq, Cerebras, NVIDIA NIM, Mistral, OpenRouter,
  Pollinations, LLMTR, Hugging Face, Zhipu, SiliconFlow, Routeway,
  Ollama Cloud, Reka).
- **Live model catalog** — `/v1/models` is the union of every provider's
  `/models`, cached for 15 minutes.
- **Failover routing** — a request tries each credentialed provider that
  serves the model; 429/5xx benched in memory, 4xx skipped.
- **OpenCode integration** — `free-tokens setup` (alias `opencode`) writes
  the provider entry to `~/.config/opencode/opencode.json` and the credential
  to `~/.local/share/opencode/auth.json`.
- **Landing page** — `packages/landing/` is a static Next.js site deployed
  to GitHub Pages; build it with `pnpm build` from the repo root.

## Quickstart

Install the `free-tokens` binary first:

```bash
./scripts/install.sh         # prebuilt release → ~/.local/bin
./scripts/install-local.sh   # or build + install from this checkout
```

One command to build, start, verify, and wire up opencode:

```bash
./scripts/start.sh        # → http://127.0.0.1:8787/v1
```

Upstream providers currently require a (free) API key — grab one and add it:

```bash
free-tokens keys add google <key>     # or: keys import-env for *_API_KEY vars
free-tokens setup                     # point opencode at the proxy
```

Manual equivalent:

```bash
cargo build --release -p free-tokens-cli
./target/release/free-tokens serve --refresh
./target/release/free-tokens setup
```

Then in opencode: `opencode run --model freetokens/gemini-2.5-flash "..."`
or just let the configured default (`freetokens/<model>`) apply.

## Commands

| Command                                                                                               | What it does                                                                                     |
| ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `free-tokens` / `free-tokens serve [--port 8787] [--refresh]`                                         | Run the local proxy (default command; auto-refreshes a missing/stale catalog)                    |
| `free-tokens keys add <provider> <key> [--label]`                                                     | Store a key                                                                                      |
| `free-tokens keys import-env`                                                                         | Import `*_API_KEY` env vars                                                                      |
| `free-tokens keys list` / `remove <id>` / `test <id>`                                                 | Manage keys                                                                                      |
| `free-tokens models [--refresh] [--provider <id>]`                                                    | List catalog                                                                                     |
| `free-tokens providers`                                                                               | Registry + signup URLs                                                                           |
| `free-tokens setup [--agent opencode] [--url ...] [--model <id>] [--dry-run]`                         | Write client config                                                                              |
| `free-tokens doctor`                                                                                  | Check keys, catalog, opencode wiring                                                             |
| `free-tokens usage [--json] [--provider <id>]`                                                        | Token usage totals (today / month / all time, per provider + model)                              |
| `free-tokens quota list` / `set <provider> --daily-tokens N --monthly-tokens N` / `remove <provider>` | Per-provider token caps shown next to usage                                                      |
| `free-tokens tui [--model <id>]`                                                                      | Interactive chat TUI over the in-process router (`/models`, `/model`, `/new`, `/undo`, `/usage`) |

## HTTP API

- `GET /v1/models` — aggregated model list (OpenAI shape + `providers` map)
- `POST /v1/chat/completions` — OpenAI chat completions, streaming (`stream:
true` → SSE passthrough) and non-streaming, with provider failover
- `GET /v1/usage` — usage summary JSON (totals, per-provider caps/remaining, top models, recent requests)
- `GET /usage` — HTML usage dashboard (same data, auto-refreshing)
- `GET /health`

## Configuration

- Key store: `~/.local/share/free-tokens/keys.json` (0600)
- Catalog cache: `~/.local/share/free-tokens/catalog-cache.json` (15 min TTL)
- Usage ledger: `~/.local/share/free-tokens/usage.jsonl` (one JSON line per served request)
- Quotas: `~/.config/free-tokens/quotas.json` (`quota set` writes it)
- Env vars: each provider's `env_key` (+ aliases like `OPEN_ROUTER_API_KEY`,
  `GOOGLE_API_KEY`) is read live — no import needed
- XDG dirs respected (`XDG_CONFIG_HOME`, `XDG_DATA_HOME`)

## Repository layout

```text
free.tokens/
├── crates/
│   ├── free-tokens-core/   # providers, keys, catalog, router, server, opencode
│   └── free-tokens-cli/    # `free-tokens` binary (clap)
├── packages/
│   └── landing/            # @freetokens/landing — Next.js static site → GitHub Pages
├── Cargo.toml              # workspace
├── Makefile                # help/build/test/lint/fmt/install targets
└── package.json            # workspace metadata (author/license convention)
```

## Development

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Adding a provider: append a `ProviderDef` to `REGISTRY` in
`crates/free-tokens-core/src/providers.rs` — only OpenAI-compatible
`/chat/completions` + `/models` endpoints belong there; other dialects need a
dedicated adapter.

## License

MIT
