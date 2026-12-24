//! Runtime configuration from environment variables.

use std::{env, fmt};

/// Where the server listens. `RUST_LOG` is read separately by the tracing setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidPort(String);

impl fmt::Display for InvalidPort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PORT must be a number from 0 to 65535, got {:?}", self.0)
    }
}

impl std::error::Error for InvalidPort {}

impl Config {
    /// Reads `HOST` (default `127.0.0.1`) and `PORT` (default `3000`).
    pub fn from_env() -> Result<Self, InvalidPort> {
        Self::from_values(env::var("HOST").ok(), env::var("PORT").ok())
    }

    fn from_values(host: Option<String>, port: Option<String>) -> Result<Self, InvalidPort> {
        let port = match port {
            Some(text) => text.parse().map_err(|_| InvalidPort(text))?,
            None => 3000,
        };
        Ok(Self {
            host: host.unwrap_or_else(|| "127.0.0.1".to_owned()),
            port,
        })
    }

    pub fn address(&self) -> (&str, u16) {
        (&self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_localhost_3000() {
        let config = Config::from_values(None, None).unwrap();
        assert_eq!(config.address(), ("127.0.0.1", 3000));
    }

    #[test]
    fn rejects_a_port_that_is_not_a_number() {
        let result = Config::from_values(None, Some("owl".to_owned()));
        assert_eq!(result, Err(InvalidPort("owl".to_owned())));
    }
}
