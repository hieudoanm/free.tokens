## free.tokens — latest build

A local, open-source proxy that aggregates free-tier LLM providers behind a
single OpenAI-compatible `/v1` endpoint — smart routing, credential failover,
and a live model catalog. Keys stay in `~/.local/share/free-tokens/keys.json`
(mode 0600) and the server binds to loopback only.

### Download

| Platform            | Asset                                        |
| ------------------- | -------------------------------------------- |
| Linux x86_64        | `cli-free-tokens-x86_64-unknown-linux-gnu`   |
| macOS Apple Silicon | `cli-free-tokens-aarch64-apple-darwin`       |
| macOS Intel         | `cli-free-tokens-x86_64-apple-darwin`        |
| Windows x86_64      | `cli-free-tokens-x86_64-pc-windows-msvc.exe` |

### Quick start

```sh
free-tokens serve                 # proxy on :8787
free-tokens keys add google <key> # add a provider key
free-tokens setup                 # point opencode at the proxy
```

Or use the one-command installer: `./scripts/start.sh` from a source checkout.

Provider keys can also come from env vars (`GEMINI_API_KEY`, `GROQ_API_KEY`,
…); see `free-tokens providers` for the full registry.
