# 08 — Tech Stack

| Layer        | Technology                                       |
| ------------ | ------------------------------------------------ |
| Core         | Rust (Cargo workspace `crates/*`)                |
| HTTP         | axum 0.8, tokio, futures-util streaming          |
| HTTP client  | reqwest (rustls)                                 |
| CLI          | clap 4 (derive)                                  |
| Serde        | serde/serde_json                                 |
| Paths        | dirs 6                                           |
| Logging      | tracing + tracing-subscriber (EnvFilter)         |
| Landing      | `packages/landing` (planned Next.js)             |
| License      | MIT                                              |
