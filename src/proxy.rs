use crate::RespCodec;
use crate::commands::dispatch;
use crate::protocol::command_name;
use crate::stats::{ClientGuard, Stats};
use futures_util::{SinkExt, StreamExt};
use std::{io, net::SocketAddr};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::codec::Framed;
use tracing::{error, info, warn};

pub async fn run_listener(listener: TcpListener, upstream: SocketAddr) -> io::Result<()> {
    Stats::initialize();
    loop {
        match listener.accept().await {
            Ok((client, _peer)) => {
                tokio::spawn(async move {
                    if let Err(error) = serve_connection(client, upstream).await {
                        error!(%error, %upstream, "proxy connection failed");
                    }
                });
            }
            Err(error) => warn!(%error, "proxy accept failed"),
        }
    }
}

async fn serve_connection(client: TcpStream, upstream: SocketAddr) -> io::Result<()> {
    let client_address = client.peer_addr().ok();
    let _client_guard = ClientGuard::new();
    info!(client = ?client_address, %upstream, "client connected");
    let mut client = Framed::new(client, RespCodec);
    let mut upstream_connection = None;
    loop {
        let request = match client.next().await {
            Some(Ok(request)) => request,
            Some(Err(error)) => {
                warn!(client = ?client_address, %error, "malformed RESP request");
                return Err(error);
            }
            None => {
                info!(client = ?client_address, "client disconnected");
                return Ok(());
            }
        };
        Stats::record_request();
        if let Some(response) = command_name(&request)?.and_then(|name| dispatch(&name)) {
            Stats::record_local_command();
            client.send(response).await?;
            continue;
        }
        if upstream_connection.is_none() {
            upstream_connection = Some(Framed::new(
                TcpStream::connect(upstream).await.inspect_err(|error| {
                    Stats::record_upstream_failure();
                    warn!(client = ?client_address, %upstream, %error, "upstream connection failed");
                })?,
                RespCodec,
            ));
        }
        let connection = upstream_connection.as_mut().expect("upstream initialized");
        Stats::record_forwarded_request();
        if let Err(error) = connection.send(request).await {
            Stats::record_upstream_failure();
            warn!(client = ?client_address, %upstream, %error, "upstream write failed");
            return Err(error);
        }
        if let Some(response) = connection.next().await.transpose().inspect_err(|error| {
            Stats::record_upstream_failure();
            warn!(client = ?client_address, %upstream, %error, "upstream read failed");
        })? {
            if let Err(error) = client.send(response).await {
                warn!(client = ?client_address, %error, "client write failed");
                return Err(error);
            }
        } else {
            Stats::record_upstream_failure();
            warn!(client = ?client_address, %upstream, "upstream disconnected");
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::serve_connection;
    use crate::RespCodec;
    use bytes::Bytes;
    use futures_util::{SinkExt, StreamExt};
    use std::time::Duration;
    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::timeout;
    use tokio_util::codec::Framed;

    #[tokio::test]
    async fn handles_ping_locally_without_connecting_upstream() {
        let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client_address = client_listener.local_addr().unwrap();
        let client_task = tokio::spawn(async move {
            let stream = TcpStream::connect(client_address).await.unwrap();
            let mut client = Framed::new(stream, RespCodec);
            client
                .send(Bytes::from_static(b"*1\r\n$4\r\nPING\r\n"))
                .await
                .unwrap();
            client.next().await.unwrap().unwrap()
        });
        let (server_stream, _) = client_listener.accept().await.unwrap();
        let server_task = tokio::spawn(serve_connection(
            server_stream,
            upstream.local_addr().unwrap(),
        ));

        assert_eq!(client_task.await.unwrap(), Bytes::from_static(b"+PONG\r\n"));
        assert!(
            timeout(Duration::from_millis(50), upstream.accept())
                .await
                .is_err()
        );
        server_task.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn reports_upstream_connect_failure() {
        let unused = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream = unused.local_addr().unwrap();
        drop(unused);

        let client_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client_address = client_listener.local_addr().unwrap();
        let client_task = tokio::spawn(async move {
            let stream = TcpStream::connect(client_address).await.unwrap();
            let mut client = Framed::new(stream, RespCodec);
            client
                .send(Bytes::from_static(b"*1\r\n$3\r\nGET\r\n"))
                .await
                .unwrap();
        });
        let (server_stream, _) = client_listener.accept().await.unwrap();
        let result = serve_connection(server_stream, upstream).await;

        assert!(result.is_err());
        client_task.await.unwrap();
    }
}
