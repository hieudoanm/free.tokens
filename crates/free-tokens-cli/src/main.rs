mod cli;
mod tui;

use clap::Parser;
use free_tokens_core::{catalog::Catalog, keys::Store, paths, router::Router, server};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "free-tokens",
    version,
    about = "Local OpenAI-compatible proxy for free LLM providers",
    long_about = "Aggregates free-tier LLM providers behind a localhost /v1 endpoint. \
                  Store keys locally, pick a model, point any OpenAI-compatible \
                  client (opencode, curl, your own app) at it."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Subcommand)]
enum Commands {
    /// Run the local proxy server (default command behavior).
    Serve(cli::ServeArgs),
    /// Manage stored provider API keys.
    Keys(cli::KeysArgs),
    /// List models across all configured providers.
    Models(cli::ModelsArgs),
    /// List supported providers and where to get free keys.
    Providers,
    /// Write the OpenCode provider config + credential.
    #[command(visible_alias = "opencode")]
    Setup(cli::SetupArgs),
    /// Check local setup: keys, catalog, opencode wiring.
    Doctor,
    /// Show token usage totals (today / month / all time, per provider).
    Usage(cli::UsageArgs),
    /// Manage per-provider token caps shown next to usage.
    Quota(cli::QuotaArgs),
    /// Interactive chat TUI over the local router.
    Tui(cli::TuiArgs),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let cli = Cli::parse();
    match cli
        .command
        .unwrap_or(Commands::Serve(cli::ServeArgs::default()))
    {
        Commands::Serve(args) => cli::serve(args).await,
        Commands::Keys(args) => cli::keys(args).await,
        Commands::Models(args) => cli::models(args).await,
        Commands::Providers => cli::providers(),
        Commands::Setup(args) => cli::setup(args).await,
        Commands::Doctor => cli::doctor().await,
        Commands::Usage(args) => cli::usage(args),
        Commands::Quota(args) => cli::quota(args),
        Commands::Tui(args) => cli::tui(args).await,
    }
}

pub(crate) async fn shared_state() -> anyhow::Result<server::AppState> {
    paths::ensure_data_dir()?;
    let store = Store::load()?;
    let catalog = Arc::new(Catalog::new());
    Ok(server::AppState {
        catalog: catalog.clone(),
        router: Arc::new(Router::new(catalog)),
        store: Arc::new(RwLock::new(store)),
    })
}
