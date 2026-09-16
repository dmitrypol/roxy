use clap::Parser;
use roxy::{RoxyServerArgs, load_config, run_listener, run_monitor};
use tokio::net::TcpListener;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> std::io::Result<()> {
    let args = RoxyServerArgs::parse();
    let config = load_config(args.config())?;
    let listener = TcpListener::bind(*config.listen()).await?;
    let monitor_listener = TcpListener::bind(*config.monitor()).await?;
    eprintln!(
        "roxy-server listening on {} -> {}",
        config.listen(),
        config.upstream()
    );
    tokio::try_join!(
        run_listener(listener, *config.upstream()),
        run_monitor(monitor_listener),
    )?;
    Ok(())
}
