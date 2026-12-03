use clap::Parser;
use tracing_subscriber::EnvFilter;

use proxy_pilot::cli::Cli;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    proxy_pilot::cli::dispatch(cli).await?;
    Ok(())
}
