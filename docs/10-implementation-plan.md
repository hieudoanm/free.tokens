# 10 — Implementation Plan

Delivered phases:

1. **Core** — provider registry, key store, catalog, paths, types.
2. **Router + server** — failover routing, axum `/v1` endpoints.
3. **CLI** — `free-tokens` binary (serve/keys/models/opencode).
4. **opencode** — config + auth generator.

Future candidates: `packages/landing` site, non-OpenAI provider
dialects (e.g. Gemini generateContent), more providers, usage tracking.
