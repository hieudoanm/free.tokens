# 00 — Overview

Product vision and scope for `free.tokens`.

- **What it is:** a local OpenAI-compatible proxy for free-tier LLM
  providers — aggregate free models behind a localhost `/v1` endpoint so
  any OpenAI-compatible client works unchanged.
- **Why it exists:** free tiers are scattered across providers with
  separate keys/limits; `free-tokens` unifies them behind one local API.
- **Surfaces:** `free-tokens` CLI (`serve`, `keys`, `models`, opencode
  setup), `free-tokens-core` library, `packages/landing` (planned).
- **Scope boundary:** loopback-only server — it holds plaintext API keys
  and must never listen publicly; modeled on freellmapi's provider
  adapters (OpenAI Chat Completions wire format throughout).
