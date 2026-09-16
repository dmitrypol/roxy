use bytes::Bytes;
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use roxy::{RespCodec, RoxyCliArgs};
use std::{io::Write, net::SocketAddr};
use tokio::net::TcpStream;
use tokio_util::codec::Framed;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args = RoxyCliArgs::parse();
    let address: SocketAddr = format!("{}:{}", args.host(), args.port())
        .parse()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    let stream = TcpStream::connect(address).await?;
    let mut framed = Framed::new(stream, RespCodec);
    framed
        .send(Bytes::from_static(b"*1\r\n$4\r\nPING\r\n"))
        .await?;
    if let Some(response) = framed.next().await.transpose()? {
        std::io::stdout().write_all(&response)?;
    }
    Ok(())
}
