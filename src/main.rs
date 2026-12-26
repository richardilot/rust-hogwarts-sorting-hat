//! Bootstrap: tracing, configuration, bind, serve, graceful shutdown.
#![forbid(unsafe_code)]

use std::{env, error::Error};

use rust_sorting_hat::{
    config::Config,
    healthcheck,
    web::{self, edition::Editions},
};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::from_env()?;
    if env::args().any(|argument| argument == "--healthcheck") {
        return Ok(healthcheck::run(&config)?);
    }

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    // Bad data must stop the app before it binds a port. The data then lives as long as the process.
    let editions: &'static Editions = Box::leak(Box::new(Editions::load()?));
    let listener = TcpListener::bind(config.address()).await?;
    tracing::info!(address = %listener.local_addr()?, "the Hat is listening");

    axum::serve(listener, web::router(editions))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    tracing::info!("the Hat is going back on its shelf");
    Ok(())
}

/// Resolves on Ctrl-C, or on SIGTERM (what `docker stop` sends).
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl-C");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}
