use crate::RespCodec;
use crate::commands::dispatch;
use crate::protocol::command_name;
use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use std::{io, net::SocketAddr};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::codec::Framed;

pub(crate) async fn serve_connection(client: TcpStream, upstream: SocketAddr) -> io::Result<()> {
    let mut client = Framed::new(client, RespCodec);
    let mut upstream_connection = None;
    while let Some(request) = client.next().await.transpose()? {
        if let Some(response) = command_name(&request)?.and_then(|name| dispatch(&name)) {
            client.send(Bytes::from_static(response)).await?;
            continue;
        }
        if upstream_connection.is_none() {
            upstream_connection = Some(Framed::new(TcpStream::connect(upstream).await?, RespCodec));
        }
        let connection = upstream_connection.as_mut().expect("upstream initialized");
        connection.send(request).await?;
        if let Some(response) = connection.next().await.transpose()? {
            client.send(response).await?;
        } else {
            return Ok(());
        }
    }
    Ok(())
}

pub async fn run_listener(listener: TcpListener, upstream: SocketAddr) -> io::Result<()> {
    loop {
        match listener.accept().await {
            Ok((client, _peer)) => {
                tokio::spawn(async move {
                    if let Err(error) = serve_connection(client, upstream).await {
                        eprintln!("proxy connection failed: {error}");
                    }
                });
            }
            Err(error) => eprintln!("proxy accept failed: {error}"),
        }
    }
}
