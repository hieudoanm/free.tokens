# 11 — Deployment

- **CLI:** `./scripts/install.sh` (prebuilt release binary → `~/.local/bin`)
  or `./scripts/install-local.sh` (build + install from this checkout);
  `cargo install --path crates/free-tokens-cli` also works.
- **Server:** runs on the user's machine, loopback-only — no deployment.
- **Landing:** `packages/landing` planned → GitHub Pages.
- **Data:** keys/config under user dirs (`paths.rs`).
