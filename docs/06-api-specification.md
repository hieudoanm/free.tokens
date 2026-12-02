# 06 — API Specification

## CLI (`free-tokens`)

- `free-tokens serve` — run the local proxy (default behavior).
- `free-tokens keys …` — manage stored provider API keys.
- `free-tokens models` — list models across configured providers.
- opencode setup command — writes `opencode.json` provider entry +
  `auth.json` credential.

## HTTP API (loopback)

OpenAI-compatible `/v1` surface via axum:
- `POST /v1/chat/completions` (streaming supported — `StreamExt`).
- `GET /v1/models` → `ModelsResponse`.
- Errors → `ErrorResponse` JSON.

Bound to loopback by default — never expose publicly.

## opencode config

`~/.config/opencode/opencode.json` provider entry (`freetokens`) +
`~/.local/share/opencode/auth.json` placeholder key.
