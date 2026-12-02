# free.tokens — local OpenAI-compatible proxy for free LLM providers
# Common tasks: make help

CARGO ?= cargo
FT ?= $(CARGO) run --release -p free-tokens-cli --
PORT ?= 8787

.PHONY: help build release run serve models keys providers setup doctor \
        test lint fmt fmt-check clippy install clean

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | \
	  awk 'BEGIN {FS = ":.*?## "}; {printf "  %-12s %s\n", $$1, $$2}'

build: ## Debug build (workspace)
	$(CARGO) build

release: ## Release build of the free-tokens CLI
	$(CARGO) build --release -p free-tokens-cli

run: release ## Run free-tokens: make run -- models
	./target/release/free-tokens $(ARGS)

serve: release ## Start the local proxy on :$(PORT)
	./target/release/free-tokens serve --port $(PORT)

models: release ## List catalog models (make models ARGS="--refresh")
	./target/release/free-tokens models $(ARGS)

keys: release ## Manage keys (make keys ARGS="list")
	./target/release/free-tokens keys $(ARGS)

providers: release ## List supported providers
	./target/release/free-tokens providers

setup: release ## Configure opencode (make setup ARGS="--model <id>")
	./target/release/free-tokens setup $(ARGS)

doctor: release ## Check local setup
	./target/release/free-tokens doctor

test: ## Run workspace tests
	$(CARGO) test --workspace

lint: clippy ## Alias for clippy

clippy: ## Clippy with warnings denied
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt: ## Format all Rust code
	$(CARGO) fmt

fmt-check: ## Verify formatting (CI check)
	$(CARGO) fmt --check

install: release ## Install free-tokens to ~/.local/bin
	cp target/release/free-tokens $${HOME}/.local/bin/free-tokens

clean: ## Remove build outputs
	$(CARGO) clean
