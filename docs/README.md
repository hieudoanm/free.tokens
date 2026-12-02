# free.tokens — Product Specification

Product strategy · Functional requirements · Architecture · Data model ·
Delivery roadmap

> This document is the product-strategy source. The normative implementation set
> is [`00`–`12`](#normative-documents). Where this document and the numbered
> documents disagree on implementation detail, the numbered documents govern.

## Normative documents

| #   | Document                                                 | Governs                                                      |
| --- | -------------------------------------------------------- | ------------------------------------------------------------ |
| 00  | [`00-overview.md`](00-overview.md)                       | Product vision and scope                                     |
| 01  | [`01-requirements.md`](01-requirements.md)               | Functional/non-functional requirements                       |
| 02  | [`02-features.md`](02-features.md)                       | User-visible behaviour                                       |
| 03  | [`03-user-stories.md`](03-user-stories.md)               | User goals and acceptance scenarios                          |
| 04  | [`04-architecture.md`](04-architecture.md)               | Crate boundaries, proxy/router design                        |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Providers, keys, catalog, request/response types             |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | CLI commands, `/v1` API, opencode config                     |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | CLI UX, landing site                                         |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy                   |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Test layers, fixtures, acceptance criteria                   |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Phased delivery plan                                         |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, releases, GitHub Pages                                   |
| 12  | [`12-operations.md`](12-operations.md)                   | Operations: monitoring, security, rollback                   |

---

## 1. Product vision

A local OpenAI-compatible proxy for free-tier LLM providers: store API
keys locally, pick a model, point any OpenAI-compatible client
(opencode, curl, your own app) at a localhost `/v1` endpoint — with
failover routing across providers.

## 2. Target users

| Persona        | Primary need                        | Desired outcome                  |
| -------------- | ----------------------------------- | -------------------------------- |
| LLM user       | Free models via one endpoint        | `free-tokens serve` → `/v1`      |
| opencode user  | One-command provider setup          | `free-tokens opencode` config    |

## 3. Scope and priorities

- **P0** — `free-tokens` CLI (serve/keys/models/…), provider registry
  (14 providers, OpenAI wire format), local key store, model catalog,
  failover router, axum `/v1` server, opencode integration.
- **P1** — `packages/landing` site, additional providers/dialects.

## 4. Functional requirements

See [`01-requirements.md`](01-requirements.md).

## 5. User journeys

### Journey A — Use free models

1. `free-tokens keys add google <key>` → `free-tokens serve` → point an
   OpenAI client at `http://localhost:<port>/v1`.

### Journey B — opencode setup

1. `free-tokens opencode` → writes provider entry + auth placeholder.

## 6. Application surface

| Surface            | Purpose                                   |
| ------------------ | ----------------------------------------- |
| `crates/free-tokens-core` | Registry, keys, catalog, router, server, opencode |
| `crates/free-tokens-cli`  | `free-tokens` binary (clap)          |
| `packages/landing` | Landing site (planned)                    |
| `scripts/`         | Installers/helpers                        |

## 7. Technical architecture

See [`04-architecture.md`](04-architecture.md) and [`architecture.md`](architecture.md).

## 8. Current implementation status

Core + CLI implemented: provider registry (14 providers), local key
store, model catalog, failover router, axum `/v1` server, opencode
generator. Repo is pre-first-commit (master, no commits yet).

## 9. Non-functional requirements

See [`01-requirements.md`](01-requirements.md).

## 10. Design and UX

See [`07-ui-ux-design.md`](07-ui-ux-design.md).

## 11. Testing strategy

See [`09-testing-strategy.md`](09-testing-strategy.md).

## 12. Deployment

See [`11-deployment.md`](11-deployment.md) and [`12-operations.md`](12-operations.md).

## 13. Contributing

See [`CONTRIBUTING.md`](../CONTRIBUTING.md) and `AGENTS.md` (when added).

## 14. License

MIT (per `Cargo.toml`).
