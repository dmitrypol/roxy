use predicates::prelude::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

#[test]
fn cli_connects_to_requested_port_and_prints_ping_response() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0; 14];
        stream.read_exact(&mut request).unwrap();
        assert_eq!(&request, b"*1\r\n$4\r\nPING\r\n");
        stream.write_all(b"+PONG\r\n").unwrap();
    });
    assert_cmd::Command::cargo_bin("roxy-cli")
        .unwrap()
        .arg("--port")
        .arg(address.port().to_string())
        .assert()
        .success()
        .stdout(predicate::eq("+PONG\r\n"));
    server.join().unwrap();
}

#[test]
fn cli_reports_connection_failure() {
    assert_cmd::Command::cargo_bin("roxy-cli")
        .unwrap()
        .arg("--port")
        .arg("1")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Connection refused"));
}
