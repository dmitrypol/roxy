use predicates::prelude::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

#[test]
fn cli_loads_config_and_prints_the_proxy_ping_response() {
    let directory = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0; 14];
        stream.read_exact(&mut request).unwrap();
        assert_eq!(&request, b"*1\r\n$4\r\nPING\r\n");
        stream.write_all(b"+PONG\r\n").unwrap();
    });
    let config_path = directory.path().join("custom.toml");
    std::fs::write(
        &config_path,
        format!("listen = \"{address}\"\nupstream = \"127.0.0.1:1\"\n"),
    )
    .unwrap();

    assert_cmd::Command::cargo_bin("roxy-cli")
        .unwrap()
        .current_dir(directory.path())
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::eq("+PONG\r\n"));
    server.join().unwrap();
}

#[test]
fn cli_reports_missing_configuration() {
    let directory = tempfile::tempdir().unwrap();
    assert_cmd::Command::cargo_bin("roxy-cli")
        .unwrap()
        .current_dir(directory.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("config.toml"));
}
