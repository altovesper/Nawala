//! Configuration from environment variables. See `.env.example`.

use std::net::SocketAddr;

use axum::http::HeaderValue;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind: SocketAddr,
    /// The one browser origin allowed by CORS; none means no cross-origin access.
    pub cors_origin: Option<HeaderValue>,
    /// Largest accepted request body, in bytes.
    pub body_limit: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{0} is not set")]
    Missing(&'static str),
    #[error("{name} is invalid: {value}")]
    Invalid { name: &'static str, value: String },
}

impl Config {
    pub const DEFAULT_BIND: &str = "127.0.0.1:8080";
    pub const DEFAULT_BODY_LIMIT: usize = 256 * 1024;

    /// Reads the process environment.
    ///
    /// # Errors
    /// When `DATABASE_URL` is missing or a value does not parse.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Reads configuration through `get`, so tests need not touch the environment.
    ///
    /// # Errors
    /// When `DATABASE_URL` is missing or a value does not parse.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let invalid = |name: &'static str, value: String| ConfigError::Invalid { name, value };
        let database_url = get("DATABASE_URL").ok_or(ConfigError::Missing("DATABASE_URL"))?;
        let bind_raw = get("NAWALA_BIND").unwrap_or_else(|| Self::DEFAULT_BIND.to_owned());
        let bind = bind_raw
            .parse()
            .map_err(|_| invalid("NAWALA_BIND", bind_raw.clone()))?;
        let cors_origin = match get("NAWALA_CORS_ORIGIN").filter(|v| !v.trim().is_empty()) {
            Some(v) => Some(HeaderValue::from_str(v.trim()).map_err(|_| invalid("NAWALA_CORS_ORIGIN", v))?),
            None => None,
        };
        let body_limit = match get("NAWALA_BODY_LIMIT") {
            Some(v) => v
                .parse()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| invalid("NAWALA_BODY_LIMIT", v))?,
            None => Self::DEFAULT_BODY_LIMIT,
        };
        Ok(Self {
            database_url,
            bind,
            cors_origin,
            body_limit,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    #[test]
    fn defaults() {
        let c = Config::from_lookup(lookup(&[("DATABASE_URL", "postgres://x")])).unwrap();
        assert_eq!(c.bind.to_string(), Config::DEFAULT_BIND);
        assert!(c.cors_origin.is_none());
        assert_eq!(c.body_limit, Config::DEFAULT_BODY_LIMIT);
    }

    #[test]
    fn missing_database_url() {
        assert!(matches!(
            Config::from_lookup(lookup(&[])),
            Err(ConfigError::Missing("DATABASE_URL"))
        ));
    }

    #[test]
    fn invalid_values() {
        let base = [("DATABASE_URL", "postgres://x"), ("NAWALA_BODY_LIMIT", "0")];
        assert!(Config::from_lookup(lookup(&base)).is_err());
        let bind = [("DATABASE_URL", "postgres://x"), ("NAWALA_BIND", "nope")];
        assert!(Config::from_lookup(lookup(&bind)).is_err());
    }
}
