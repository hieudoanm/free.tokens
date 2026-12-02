# 01 — Requirements

## Functional requirements

- **FR-1** `free-tokens serve` — local axum server exposing an
  OpenAI-compatible `/v1` surface (chat completions, models).
- **FR-2** `free-tokens keys` — manage stored provider API keys locally.
- **FR-3** `free-tokens models` — list models across configured providers.
- **FR-4** Provider registry — 14 providers (Google, Groq, Cerebras,
  Nvidia, Mistral, OpenRouter, Pollinations, Llmtr, HuggingFace, Zhipu,
  Siliconflow, Routeway, OllamaCloud, ReArt), all OpenAI wire format.
- **FR-5** Model catalog + failover router across providers.
- **FR-6** opencode integration — generate provider entry in
  `~/.config/opencode/opencode.json` + placeholder credential in
  `~/.local/share/opencode/auth.json`.
- **FR-7** Loopback-only bind by default.

## Non-functional requirements

- **NFR-1** Local key store — keys never leave the machine except to
  their own provider.
- **NFR-2** Server binds loopback only; never a public interface.
- **NFR-3** `cargo test --workspace` + clippy/fmt clean.
- **NFR-4** New providers: append a `ProviderDef` to `REGISTRY`; non-
  OpenAI dialects need a dedicated adapter — never fake the wire format.
