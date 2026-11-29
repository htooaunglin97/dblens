//! PgLens composition root.
//!
//! Wires concrete adapters into application use cases and starts the local
//! HTTP shell. This is the only place that knows about every layer.

use std::sync::Arc;

use pglens_http::AppState;
use pglens_postgres::StubCatalog;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,pglens=debug".into()),
        )
        .init();

    let port: u16 = std::env::var("PGLENS_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(7878);

    // A fresh token on every start. It is delivered in the URL fragment so it
    // never appears in a request line or server access log.
    let token = match std::env::var("PGLENS_TOKEN") {
        Ok(token) if !token.is_empty() => {
            tracing::warn!("using PGLENS_TOKEN from the environment (development only)");
            token
        }
        _ => format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple()),
    };

    let state = AppState {
        token: Arc::from(token.as_str()),
        catalog: Arc::new(StubCatalog),
    };

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    tracing::info!("open http://127.0.0.1:{port}/#token={token}");

    axum::serve(listener, pglens_http::router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

/// Resolves on Ctrl+C or SIGTERM so in-flight requests can finish.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }

    tracing::info!("shutdown signal received");
}
