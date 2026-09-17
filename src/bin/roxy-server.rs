use clap::Parser;
use roxy::{RoxyServerArgs, load_config, run_listener, run_monitor};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> std::io::Result<()> {
    init_tracing();
    let args = RoxyServerArgs::parse();
    let config = load_config(args.config())?;
    let listener = TcpListener::bind(*config.listen()).await?;
    let monitor_listener = TcpListener::bind(*config.monitor()).await?;
    info!(
        listen = %config.listen(),
        upstream = %config.upstream(),
        "roxy-server started"
    );
    tokio::try_join!(
        run_listener(listener, *config.upstream()),
        run_monitor(monitor_listener),
    )?;
    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}
