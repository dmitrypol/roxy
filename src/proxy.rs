use crate::RespCodec;
use crate::commands::dispatch;
use crate::protocol::command_name;
use crate::stats::{ClientGuard, Stats};
use futures_util::{SinkExt, StreamExt};
use std::{io, net::SocketAddr};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::codec::Framed;

pub(crate) async fn serve_connection(client: TcpStream, upstream: SocketAddr) -> io::Result<()> {
    let _client_guard = ClientGuard::new();
    let mut client = Framed::new(client, RespCodec);
    let mut upstream_connection = None;
    while let Some(request) = client.next().await.transpose()? {
        Stats::record_request();
        if let Some(response) = command_name(&request)?.and_then(|name| dispatch(&name)) {
            Stats::record_local_command();
            client.send(response).await?;
            continue;
        }
        if upstream_connection.is_none() {
            upstream_connection = Some(Framed::new(
                TcpStream::connect(upstream).await.inspect_err(|_| {
                    Stats::record_upstream_failure();
                })?,
                RespCodec,
            ));
        }
        let connection = upstream_connection.as_mut().expect("upstream initialized");
        Stats::record_forwarded_request();
        if let Err(error) = connection.send(request).await {
            Stats::record_upstream_failure();
            return Err(error);
        }
        if let Some(response) = connection.next().await.transpose().inspect_err(|_| {
            Stats::record_upstream_failure();
        })? {
            client.send(response).await?;
        } else {
            Stats::record_upstream_failure();
            return Ok(());
        }
    }
    Ok(())
}

pub async fn run_listener(listener: TcpListener, upstream: SocketAddr) -> io::Result<()> {
    Stats::initialize();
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
