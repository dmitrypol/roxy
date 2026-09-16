use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use roxy::{RespCodec, run_listener};
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tokio_util::codec::Framed;

async fn start_proxy(upstream: std::net::SocketAddr) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = run_listener(listener, upstream).await;
    });
    address
}

#[tokio::test]
async fn responds_to_ping_without_opening_an_upstream_connection() {
    let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy = start_proxy(upstream.local_addr().unwrap()).await;
    let mut client = Framed::new(TcpStream::connect(proxy).await.unwrap(), RespCodec);

    client
        .send(Bytes::from_static(b"*1\r\n$4\r\nPING\r\n"))
        .await
        .unwrap();
    assert_eq!(
        client.next().await.unwrap().unwrap(),
        Bytes::from_static(b"+PONG\r\n")
    );
    assert!(
        timeout(Duration::from_millis(50), upstream.accept())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn serves_stats_with_proxy_statistics() {
    let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy = start_proxy(upstream.local_addr().unwrap()).await;
    let mut client = Framed::new(TcpStream::connect(proxy).await.unwrap(), RespCodec);

    client
        .send(Bytes::from_static(b"*1\r\n$5\r\nSTATS\r\n"))
        .await
        .unwrap();
    let response = client.next().await.unwrap().unwrap();
    let response = String::from_utf8(response.to_vec()).unwrap();
    for field in [
        "active_clients:",
        "total_requests:",
        "local_commands:",
        "forwarded_requests:",
        "upstream_failures:",
        "uptime_seconds:",
    ] {
        assert!(response.contains(field), "missing {field} in {response:?}");
    }
    assert!(
        timeout(Duration::from_millis(50), upstream.accept())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn forwards_unknown_requests_and_responses_byte_for_byte() {
    let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_address = upstream.local_addr().unwrap();
    let upstream_task = tokio::spawn(async move {
        let (socket, _) = upstream.accept().await.unwrap();
        let mut framed = Framed::new(socket, RespCodec);
        let request = framed.next().await.unwrap().unwrap();
        assert_eq!(
            request,
            Bytes::from_static(b"*2\r\n$3\r\nGET\r\n$3\r\nkey\r\n")
        );
        framed
            .send(Bytes::from_static(b"$5\r\nvalue\r\n"))
            .await
            .unwrap();
    });
    let proxy = start_proxy(upstream_address).await;
    let mut client = Framed::new(TcpStream::connect(proxy).await.unwrap(), RespCodec);
    client
        .send(Bytes::from_static(b"*2\r\n$3\r\nGET\r\n$3\r\nkey\r\n"))
        .await
        .unwrap();
    assert_eq!(
        client.next().await.unwrap().unwrap(),
        Bytes::from_static(b"$5\r\nvalue\r\n")
    );
    upstream_task.await.unwrap();
}
