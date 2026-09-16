use crate::stats::Stats;
use std::io;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

const MAX_REQUEST_LENGTH: usize = 8 * 1024;

pub async fn run_monitor(listener: TcpListener) -> io::Result<()> {
    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(error) = handle_connection(stream).await {
                eprintln!("monitor connection failed: {error}");
            }
        });
    }
}

async fn handle_connection(stream: TcpStream) -> io::Result<()> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut request_line = String::new();
    let bytes = reader.read_line(&mut request_line).await?;
    let (status, body, content_type) = if bytes == 0 || bytes > MAX_REQUEST_LENGTH {
        (
            "400 Bad Request",
            String::from("bad request"),
            "text/plain; charset=utf-8",
        )
    } else {
        match request_line
            .split_whitespace()
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["GET", "/stats", _] => ("200 OK", stats_body(), "application/json"),
            [method, _, _] if *method != "GET" => (
                "405 Method Not Allowed",
                String::new(),
                "text/plain; charset=utf-8",
            ),
            _ => ("404 Not Found", String::new(), "text/plain; charset=utf-8"),
        }
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    write_half.write_all(response.as_bytes()).await?;
    write_half.shutdown().await
}

fn stats_body() -> String {
    let stats = Stats::snapshot();
    format!(
        "{{\"uptime_seconds\":{},\"active_clients\":{},\"total_requests\":{},\"local_commands\":{},\"forwarded_requests\":{},\"upstream_failures\":{}}}",
        stats.uptime_seconds,
        stats.active_clients,
        stats.total_requests,
        stats.local_commands,
        stats.forwarded_requests,
        stats.upstream_failures,
    )
}

#[cfg(test)]
mod tests {
    use super::handle_connection;
    use std::io::Read;
    use std::net::TcpListener;
    use std::thread;

    fn request(raw: &[u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            let (stream, _) = listener.accept().unwrap();
            stream.set_nonblocking(true).unwrap();
            runtime.block_on(async {
                let stream = tokio::net::TcpStream::from_std(stream).unwrap();
                handle_connection(stream).await.unwrap();
            });
        });
        let mut client = std::net::TcpStream::connect(address).unwrap();
        std::io::Write::write_all(&mut client, raw).unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        server.join().unwrap();
        response
    }

    #[test]
    fn serves_stats_as_json() {
        let response = request(b"GET /stats HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(response.contains("Content-Type: application/json\r\n"));
        for field in [
            "\"uptime_seconds\":",
            "\"active_clients\":",
            "\"total_requests\":",
            "\"local_commands\":",
            "\"forwarded_requests\":",
            "\"upstream_failures\":",
        ] {
            assert!(response.contains(field));
        }
    }

    #[test]
    fn rejects_non_get_and_unknown_paths() {
        assert!(request(b"POST /stats HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405"));
        assert!(request(b"GET /other HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
    }
}
