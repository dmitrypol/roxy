use bytes::Bytes;
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use roxy::{RespCodec, RoxyArgs, load_config};
use std::io::Write;
use tokio::net::TcpStream;
use tokio_util::codec::Framed;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args = RoxyArgs::parse();
    let config = load_config(args.config)?;
    let stream = TcpStream::connect(*config.listen()).await?;
    let mut framed = Framed::new(stream, RespCodec);
    framed
        .send(Bytes::from_static(b"*1\r\n$4\r\nPING\r\n"))
        .await?;
    if let Some(response) = framed.next().await.transpose()? {
        std::io::stdout().write_all(&response)?;
    }
    Ok(())
}
