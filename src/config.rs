//! Settings from `VDB_*` environment variables. Connection values come from the customer portal.

use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Config {
    pub addr: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
    /// CA certificate path. When set, TLS is required and the host name is verified.
    pub ssl_ca: Option<String>,
    pub pool_size: u32,
    pub connect_timeout: Duration,
    pub query_timeout: Duration,
}

/// Collected configuration problems, reported together.
#[derive(Debug, PartialEq, Eq)]
pub struct ConfigError(pub Vec<String>);

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("; "))
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Build a config from a lookup function (`std::env::var(..).ok()` in production).
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut errors = Vec::new();
        let get = |name: &str| lookup(name).filter(|v| !v.is_empty());
        let mut required = |name: &str| {
            get(name).unwrap_or_else(|| {
                errors.push(format!("{name} is required"));
                String::new()
            })
        };
        let host = required("VDB_HOST");
        let user = required("VDB_USER");
        let password = required("VDB_PASSWORD");
        let database = required("VDB_DATABASE");

        fn parse<T: std::str::FromStr>(
            errors: &mut Vec<String>,
            name: &str,
            raw: Option<String>,
            fallback: T,
            valid: impl Fn(&T) -> bool,
        ) -> T {
            match raw {
                None => fallback,
                Some(raw) => match raw.parse::<T>() {
                    Ok(v) if valid(&v) => v,
                    _ => {
                        errors.push(format!("{name} has an invalid value \"{raw}\""));
                        fallback
                    }
                },
            }
        }
        let port = parse(&mut errors, "VDB_PORT", get("VDB_PORT"), 3306u16, |p| {
            *p > 0
        });
        let pool_size = parse(
            &mut errors,
            "VDB_POOL_SIZE",
            get("VDB_POOL_SIZE"),
            10u32,
            |n| (1..=500).contains(n),
        );
        let connect_ms = parse(
            &mut errors,
            "VDB_CONNECT_TIMEOUT_MS",
            get("VDB_CONNECT_TIMEOUT_MS"),
            5_000u64,
            |n| *n >= 100,
        );
        let query_ms = parse(
            &mut errors,
            "VDB_QUERY_TIMEOUT_MS",
            get("VDB_QUERY_TIMEOUT_MS"),
            10_000u64,
            |n| *n >= 100,
        );

        if !errors.is_empty() {
            return Err(ConfigError(errors));
        }
        Ok(Self {
            addr: get("ADDR").unwrap_or_else(|| "0.0.0.0:8080".to_owned()),
            host,
            port,
            user,
            password,
            database,
            ssl_ca: get("VDB_SSL_CA"),
            pool_size,
            connect_timeout: Duration::from_millis(connect_ms),
            query_timeout: Duration::from_millis(query_ms),
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |name| map.get(name).cloned()
    }

    const BASE: [(&str, &str); 4] = [
        ("VDB_HOST", "db.example.test"),
        ("VDB_USER", "app"),
        ("VDB_PASSWORD", "unit-test-only"),
        ("VDB_DATABASE", "notes"),
    ];

    #[test]
    fn defaults() {
        let cfg = Config::from_lookup(lookup(&BASE)).unwrap();
        assert_eq!(cfg.port, 3306);
        assert_eq!(cfg.pool_size, 10);
        assert_eq!(cfg.connect_timeout, Duration::from_secs(5));
        assert_eq!(cfg.query_timeout, Duration::from_secs(10));
        assert_eq!(cfg.ssl_ca, None);
        assert_eq!(cfg.addr, "0.0.0.0:8080");
    }

    #[test]
    fn overrides() {
        let mut pairs = BASE.to_vec();
        pairs.extend([
            ("VDB_PORT", "3307"),
            ("VDB_SSL_CA", "/ca.pem"),
            ("VDB_POOL_SIZE", "4"),
        ]);
        let cfg = Config::from_lookup(lookup(&pairs)).unwrap();
        assert_eq!((cfg.port, cfg.pool_size), (3307, 4));
        assert_eq!(cfg.ssl_ca.as_deref(), Some("/ca.pem"));
    }

    #[test]
    fn errors_are_collected() {
        let err = Config::from_lookup(lookup(&[("VDB_PORT", "70000"), ("VDB_POOL_SIZE", "0")]))
            .unwrap_err()
            .to_string();
        for want in [
            "VDB_HOST is required",
            "VDB_PASSWORD is required",
            "VDB_PORT",
            "VDB_POOL_SIZE",
        ] {
            assert!(err.contains(want), "{err} does not mention {want}");
        }
    }
}
