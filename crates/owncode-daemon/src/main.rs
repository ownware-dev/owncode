use anyhow::Result;
use clap::Parser;
use owncode_protocol::PROTOCOL_VERSION;
use owncode_runtime::Runtime;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "owncode-daemon",
    version,
    about = "OwnCode local control-plane daemon"
)]
struct Args {
    /// Print the IPC protocol version and health JSON, then exit.
    #[arg(long)]
    print_health: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();
    let runtime = Runtime::try_new()?;
    let health = runtime.health(env!("CARGO_PKG_VERSION"));

    if args.print_health {
        println!("{}", serde_json::to_string_pretty(&health)?);
        return Ok(());
    }

    info!(
        version = %health.version,
        protocol_version = PROTOCOL_VERSION,
        "owncode-daemon initialized (IPC listener scheduled for M1); press Ctrl+C to stop"
    );
    tokio::signal::ctrl_c().await?;
    info!("owncode-daemon shutting down cleanly");
    Ok(())
}
