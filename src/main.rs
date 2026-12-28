use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;
use vdb_mariadb_rust_example::{app, config::Config, db, AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .json()
        .init();

    let cfg = Config::from_env()?;
    let pool = db::connect(&cfg).await?;
    db::migrate(&pool).await?;

    let state = AppState {
        pool: pool.clone(),
        query_timeout: cfg.query_timeout,
    };
    let listener = TcpListener::bind(&cfg.addr).await?;
    tracing::info!(addr = %cfg.addr, "listening");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    // In-flight requests are done; close the pool cleanly.
    pool.close().await;
    tracing::info!("stopped");
    Ok(())
}

/// Resolve on SIGINT or SIGTERM.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
