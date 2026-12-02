#!/usr/bin/env bash
#
# install.sh — Install free-tokens from the latest GitHub release, or build
# from source if no prebuilt binary is published.
#
# Usage:
#   ./scripts/install.sh
#   INSTALL_DIR=/usr/local/bin ./scripts/install.sh
set -euo pipefail

REPO="hieudoanm/free.tokens"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

# Private temp dir for downloads/builds; cleaned up on exit.
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Installing free-tokens..."

OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"
case "$ARCH" in
    x86_64 | amd64) ARCH="x86_64" ;;
    arm64 | aarch64) ARCH="aarch64" ;;
esac

case "$OS" in
    linux)  TRIPLE="${ARCH}-unknown-linux-gnu" ;;
    darwin) TRIPLE="${ARCH}-apple-darwin" ;;
    *)      TRIPLE="x86_64-pc-windows-msvc" ;;
esac

BINARY_URL="https://github.com/${REPO}/releases/latest/download/cli-free-tokens-${TRIPLE}"
[[ "$OS" != "linux" && "$OS" != "darwin" ]] && BINARY_URL="${BINARY_URL}.exe"

if command -v curl >/dev/null 2>&1; then
    if curl -fsSL "$BINARY_URL" -o "$TMP_DIR/free-tokens" 2>/dev/null; then
        chmod +x "$TMP_DIR/free-tokens"
        mkdir -p "$INSTALL_DIR"
        install -m 0755 "$TMP_DIR/free-tokens" "$INSTALL_DIR/free-tokens"
        echo "free-tokens installed to ${INSTALL_DIR}/free-tokens"
        "$INSTALL_DIR/free-tokens" --help >/dev/null
        exit 0
    fi
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust toolchain not found. Please install Rust from https://rustup.rs"
    exit 1
fi

git clone --depth 1 "https://github.com/${REPO}.git" "$TMP_DIR/free.tokens"
cd "$TMP_DIR/free.tokens"
cargo build --release -p free-tokens-cli
mkdir -p "$INSTALL_DIR"
install -m 0755 target/release/free-tokens "$INSTALL_DIR/free-tokens"
echo "free-tokens installed to ${INSTALL_DIR}/free-tokens"
"$INSTALL_DIR/free-tokens" --help >/dev/null
