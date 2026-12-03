//! Web layer of Pixagency.
//!
//! Builds the `axum` router that serves the REST API, the Server-Sent Events
//! stream (ADR 0002) and the embedded HTML/JS interface (ADR 0001). Handlers
//! only talk to the application layer through the [`SessionUseCases`] port.

mod assets;
mod error;
mod events;
mod sessions;

use std::sync::Arc;

use axum::routing::{get, put};
use axum::{Json, Router};
use pixagency_application::SessionUseCases;
use serde::Serialize;
use tokio_util::sync::CancellationToken;

/// Shared state injected into every handler.
///
/// Handlers only see the [`SessionUseCases`] input port (**Dependency
/// Injection**): any implementation, including a test fake, can be plugged in.
#[derive(Clone)]
pub struct AppState {
    /// Session use cases.
    pub service: Arc<dyn SessionUseCases>,
    /// Cancelled when the server shuts down, to end long-lived SSE streams
    /// that would otherwise block the graceful shutdown.
    pub shutdown: CancellationToken,
}

/// Builds the complete HTTP router.
///
/// Routes:
/// - `GET /api/health`: liveness probe;
/// - `GET /api/sessions`: list of sessions;
/// - `PUT /api/sessions/{id}`: report the state of a session;
/// - `GET /api/events`: SSE stream of session events;
/// - any other `GET`/`HEAD`: static assets of the interface (`405` otherwise).
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/sessions", get(sessions::list))
        .route("/api/sessions/{id}", put(sessions::report))
        .route("/api/events", get(events::stream))
        .fallback(assets::serve)
        .with_state(state)
}

/// Body returned by the health endpoint.
#[derive(Serialize)]
struct Health {
    status: &'static str,
}

/// Answers `{"status":"ok"}` while the process is alive.
async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}
