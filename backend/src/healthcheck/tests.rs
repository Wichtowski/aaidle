use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener},
    thread,
    time::Duration,
};

use super::*;

const KEY: &str = "test-health-key-with-at-least-32-bytes";
const TIMEOUT: Duration = Duration::from_secs(2);

/// Serves one connection with `response` and returns the request head it received
fn serve_once(response: &'static str) -> (SocketAddr, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("listener address");
    let handle = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept probe");
        let mut reader = BufReader::new(stream);
        let mut head = Vec::new();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).expect("read request line");
            if line == "\r\n" || line.is_empty() {
                break;
            }
            head.push(line.trim_end().to_owned());
        }
        reader
            .get_mut()
            .write_all(response.as_bytes())
            .expect("write response");
        head
    });
    (address, handle)
}

fn unused_address() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind probe port");
    listener.local_addr().expect("probe port address")
}

#[test]
fn wildcard_bind_addresses_are_probed_on_loopback() {
    let cases = [
        ("0.0.0.0:8080", "127.0.0.1:8080"),
        ("[::]:8080", "[::1]:8080"),
        ("10.0.0.5:9000", "10.0.0.5:9000"),
        ("[::1]:7000", "[::1]:7000"),
    ];
    for (bind, expected) in cases {
        assert_eq!(
            probe_target(bind.parse().unwrap()),
            expected.parse::<SocketAddr>().unwrap()
        );
    }
}

#[test]
fn probe_sends_the_health_key_and_accepts_200() {
    let (address, server) =
        serve_once("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}");

    assert_eq!(probe(address, KEY, TIMEOUT), Ok(()));

    let head = server.join().expect("server thread");
    assert_eq!(head[0], "GET /api/v1/health HTTP/1.1");
    assert!(head.contains(&format!("x-aaidle-health-key: {KEY}")));
    assert!(head.contains(&"Connection: close".to_owned()));
}

#[test]
fn probe_rejects_non_200_and_malformed_responses() {
    for response in [
        "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n",
        "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n",
        "garbage",
        "",
    ] {
        let (address, server) = serve_once(response);
        let error = probe(address, KEY, TIMEOUT).expect_err("non-200 must fail");
        assert!(error.starts_with("unexpected health response"), "{error}");
        server.join().expect("server thread");
    }
}

#[test]
fn probe_reports_connection_failures() {
    let error = probe(unused_address(), KEY, TIMEOUT).expect_err("closed port must fail");
    assert!(error.starts_with("cannot connect to"), "{error}");
}

#[test]
fn run_maps_the_probe_result_to_an_exit_code() {
    let (address, server) = serve_once("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    assert_eq!(run(address, KEY), 0);
    server.join().expect("server thread");

    assert_eq!(run(unused_address(), KEY), 1);
}
