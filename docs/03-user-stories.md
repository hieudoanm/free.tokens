# 03 — User Stories

- **As an LLM user**, I want one local endpoint for many free providers.
  *Acceptance:* `free-tokens serve` → OpenAI client hits `/v1`.
- **As a user**, I want my keys stored locally. *Acceptance:* `keys`
  commands manage a local store; nothing is uploaded.
- **As an opencode user**, I want one-command setup. *Acceptance:*
  opencode config + auth entry generated with placeholder key.
- **As a user**, I want resilience. *Acceptance:* router fails over
  across providers on errors.
- **As a security-conscious user**, I want loopback only. *Acceptance:*
  server refuses/binds localhost by default.
