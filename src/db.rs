//! Connection pool with verifying TLS, and embedded migrations.

use std::time::Duration;

use sqlx::mysql::{MySqlConnectOptions, MySqlPool, MySqlPoolOptions, MySqlSslMode};

use crate::config::Config;

/// Connect options: TLS with CA + host-name verification when a CA is configured.
pub fn connect_options(cfg: &Config) -> MySqlConnectOptions {
    let options = MySqlConnectOptions::new()
        .host(&cfg.host)
        .port(cfg.port)
        .username(&cfg.user)
        .password(&cfg.password)
        .database(&cfg.database)
        .charset("utf8mb4");
    match &cfg.ssl_ca {
        Some(ca) => options.ssl_mode(MySqlSslMode::VerifyIdentity).ssl_ca(ca),
        None => options.ssl_mode(MySqlSslMode::Preferred),
    }
}

/// Create the pool and check that the server answers.
pub async fn connect(cfg: &Config) -> Result<MySqlPool, sqlx::Error> {
    MySqlPoolOptions::new()
        .max_connections(cfg.pool_size)
        .acquire_timeout(cfg.connect_timeout)
        .idle_timeout(Duration::from_secs(60))
        .max_lifetime(Duration::from_secs(300)) // recycle so a failover is picked up
        .test_before_acquire(true)
        .connect_with(connect_options(cfg))
        .await
}

/// Apply `migrations/*.sql` (embedded at compile time). sqlx serialises concurrent runs
/// with `GET_LOCK` and records applied versions in `_sqlx_migrations`.
pub async fn migrate(pool: &MySqlPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}
