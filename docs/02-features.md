# 02 — Features

| Feature       | Component          | Description                            |
| ------------- | ------------------ | -------------------------------------- |
| Proxy server  | `server.rs`        | axum `/v1` OpenAI-compatible endpoints |
| Key store     | `keys.rs`          | Local provider API key management      |
| Catalog       | `catalog.rs`       | Model catalog across providers         |
| Router        | `router.rs`        | Failover routing across providers      |
| Providers     | `providers.rs`     | 14-provider static registry            |
| Paths         | `paths.rs`         | Config/data dirs                       |
| opencode      | `opencode.rs`      | opencode.json + auth.json generator    |
| CLI           | `free-tokens-cli`  | serve/keys/models/opencode commands    |
| Types         | `types.rs`         | ChatCompletionRequest/Response, ModelsResponse |
| Landing       | `packages/landing` | Site (planned)                         |
