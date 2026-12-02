# 05 — Data Model

- **`ProviderId`** — kebab-case enum of 14 providers; each `ProviderDef`
  in `REGISTRY` declares endpoints/models.
- **Key store** — provider → API key, persisted locally (`keys.rs`,
  `paths.rs`).
- **Catalog** — `ModelEntry` list across configured providers.
- **Wire types** — `ChatCompletionRequest`, `ChatCompletionResponse`,
  `ModelsResponse`, `ErrorResponse` — OpenAI-compatible JSON.
- **Router state** — provider health/failover ordering in `router.rs`.
- **opencode artifacts** — provider entry in `opencode.json`,
  `LOCAL_API_KEY` placeholder (`"free-tokens-local"`) in `auth.json`.
