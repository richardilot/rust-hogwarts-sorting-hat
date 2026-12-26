//! `--healthcheck`: asks a running server whether it is well (FR-18).
//!
//! The container image has no shell and no curl, so the binary checks itself.

use std::{
    io::{self, Read, Write},
    net::{IpAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

use crate::config::Config;

const TIMEOUT: Duration = Duration::from_secs(3);

/// Succeeds if `/healthz` on the configured address answers with 200.
pub fn run(config: &Config) -> io::Result<()> {
    let mut address = config
        .address()
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::other("HOST has no address"))?;
    // A server that listens on every address is reached through the loopback one.
    if address.ip().is_unspecified() {
        address.set_ip(match address.ip() {
            IpAddr::V4(_) => std::net::Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(_) => std::net::Ipv6Addr::LOCALHOST.into(),
        });
    }

    let mut stream = TcpStream::connect_timeout(&address, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;

    let mut status_line = [0; b"HTTP/1.1 200".len()];
    stream.read_exact(&mut status_line)?;
    if &status_line == b"HTTP/1.1 200" {
        Ok(())
    } else {
        Err(io::Error::other("/healthz did not answer with 200"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    /// Runs the check against a server that gives one fixed answer.
    fn check(host: &str, answer: &'static [u8]) -> io::Result<()> {
        let listener = TcpListener::bind((host, 0)).unwrap();
        let config = Config {
            host: host.to_owned(),
            port: listener.local_addr().unwrap().port(),
        };
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 512];
            let length = stream.read(&mut request).unwrap();
            assert!(request[..length].starts_with(b"GET /healthz HTTP/1.1\r\n"));
            stream.write_all(answer).unwrap();
        });
        let result = run(&config);
        server.join().unwrap();
        result
    }

    #[test]
    fn a_healthy_server_passes() {
        for host in ["127.0.0.1", "0.0.0.0"] {
            assert!(check(host, b"HTTP/1.1 200 OK\r\n\r\nok").is_ok());
        }
    }

    #[test]
    fn anything_else_fails() {
        assert!(check("127.0.0.1", b"HTTP/1.1 500 Internal Server Error\r\n\r\n").is_err());
        assert!(check("127.0.0.1", b"").is_err());

        // Nobody listens on a port that was just released.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let config = Config {
            host: "127.0.0.1".to_owned(),
            port,
        };
        assert!(run(&config).is_err());
    }
}
