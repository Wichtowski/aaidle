//! Container healthcheck probe: `aidle-api healthcheck` exits 0 when the local API answers 200.
//!
//! It opens one plain TCP connection without a shell, curl or child processes, so a slow API
//! cannot pile up probe processes inside the container's PID limit.

use std::{
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream},
    time::Duration,
};

use crate::api::v1::HEALTH_KEY_HEADER;

const HEALTH_PATH: &str = "/api/v1/health";
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_RESPONSE_BYTES: u64 = 4096;

/// Address the probe connects to: a wildcard bind address becomes the matching loopback address
pub fn probe_target(bind_addr: SocketAddr) -> SocketAddr {
    let ip = match bind_addr.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        ip => ip,
    };
    SocketAddr::new(ip, bind_addr.port())
}

/// Requests the health endpoint once and succeeds only on HTTP 200
pub fn probe(target: SocketAddr, health_key: &str, timeout: Duration) -> Result<(), String> {
    let mut stream = TcpStream::connect_timeout(&target, timeout)
        .map_err(|error| format!("cannot connect to {target}: {error}"))?;
    stream
        .set_read_timeout(Some(timeout))
        .and_then(|()| stream.set_write_timeout(Some(timeout)))
        .map_err(|error| format!("cannot set socket timeouts: {error}"))?;

    let request = format!(
        "GET {HEALTH_PATH} HTTP/1.1\r\nHost: {target}\r\n{HEALTH_KEY_HEADER}: {health_key}\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("cannot send the health request: {error}"))?;

    let mut response = Vec::new();
    stream
        .take(MAX_RESPONSE_BYTES)
        .read_to_end(&mut response)
        .map_err(|error| format!("cannot read the health response: {error}"))?;

    let status_line = response
        .split(|byte| *byte == b'\n')
        .next()
        .map(|line| String::from_utf8_lossy(line).trim_end().to_owned())
        .unwrap_or_default();
    match status_line.split_whitespace().nth(1) {
        Some("200") => Ok(()),
        _ => Err(format!("unexpected health response: {status_line:?}")),
    }
}

/// Process exit code for the healthcheck subcommand
pub fn run(bind_addr: SocketAddr, health_key: &str) -> i32 {
    match probe(probe_target(bind_addr), health_key, PROBE_TIMEOUT) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("healthcheck failed: {error}");
            1
        }
    }
}

#[cfg(test)]
mod tests;
