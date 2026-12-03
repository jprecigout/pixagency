//! Pixagency server executable.
//!
//! This is the **Composition Root**: the only place that knows every concrete
//! type. It builds the adapters, injects them into the application service
//! (**Dependency Injection**) and starts the HTTP server.

mod banner;

use std::io::{IsTerminal, Write};
use std::net::SocketAddr;
use std::num::NonZeroUsize;
use std::sync::Arc;

use anyhow::Context;
use pixagency_application::{SessionService, SessionUseCases};
use pixagency_infrastructure::{InMemorySessionRepository, SystemClock};
use pixagency_web::{router, AccessToken, AppState};
use tokio_util::sync::CancellationToken;
use tracing_subscriber::EnvFilter;

/// Listen address used when `PIXAGENCY_ADDR` is not set.
const DEFAULT_ADDR: &str = "0.0.0.0:8080";

/// Events buffered per SSE subscriber before it is asked to resync.
const EVENT_CAPACITY: NonZeroUsize = NonZeroUsize::new(256).expect("256 is not zero");

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Log level comes from RUST_LOG, `info` by default.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let addr: SocketAddr = std::env::var("PIXAGENCY_ADDR")
        .unwrap_or_else(|_| DEFAULT_ADDR.to_owned())
        .parse()
        .context("PIXAGENCY_ADDR must be a socket address such as 0.0.0.0:8080")?;

    let service = SessionService::new(
        Arc::new(InMemorySessionRepository::new()),
        Arc::new(SystemClock),
        EVENT_CAPACITY,
    );
    // Optional shared secret for the write routes (hooks, PUT).
    let write_token = std::env::var("PIXAGENCY_TOKEN")
        .ok()
        .and_then(AccessToken::new);
    let write_token_set = write_token.is_some();
    if !write_token_set {
        tracing::warn!("PIXAGENCY_TOKEN is not set: write routes accept anyone");
    }

    let shutdown = CancellationToken::new();
    let app = router(AppState {
        service: Arc::new(service) as Arc<dyn SessionUseCases>,
        shutdown: shutdown.clone(),
        write_token,
    });

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("cannot bind {addr}"))?;
    // Banner once the address is bound, so it only shows a working URL.
    if banner::enabled(std::env::var("PIXAGENCY_BANNER").ok().as_deref()) {
        let stdout = std::io::stdout();
        let style = banner::Style::detect(
            stdout.is_terminal(),
            std::env::var_os("NO_COLOR").as_deref(),
            std::env::var_os("TERM").as_deref(),
        );
        let info = banner::BannerInfo {
            version: env!("CARGO_PKG_VERSION"),
            addr,
            token_required: write_token_set,
        };
        // A banner that cannot be written (closed stdout) must not stop the server.
        let _ = stdout
            .lock()
            .write_all(banner::render(&info, style).as_bytes());
    }
    tracing::info!(%addr, "pixagency listening");

    // One token drives both the HTTP server and the open SSE streams, so
    // `docker stop` completes immediately instead of waiting for clients.
    let trigger = shutdown.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        trigger.cancel();
    });

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown.cancelled_owned())
        .await
        .context("http server failed")?;
    tracing::info!("pixagency stopped");
    Ok(())
}

/// Resolves on Ctrl+C or SIGTERM (sent by `docker stop`).
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for ctrl-c");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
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
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
