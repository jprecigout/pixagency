//! Web layer of Pixagency.
//!
//! Builds the `axum` router that serves the REST API, the Server-Sent Events
//! stream (ADR 0002) and the embedded HTML/JS interface (ADR 0001). Handlers
//! only talk to the application layer through the [`SessionUseCases`] port.

mod assets;
mod auth;
mod error;
mod events;
mod hooks;
mod sessions;

use std::sync::Arc;

use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use pixagency_application::SessionUseCases;
use serde::Serialize;
use tokio_util::sync::CancellationToken;

pub use auth::AccessToken;

/// Maximum size of a hook payload (16 MiB).
const HOOK_BODY_LIMIT: usize = 16 * 1024 * 1024;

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
    /// Token required by the write routes; `None` disables authentication.
    pub write_token: Option<AccessToken>,
}

/// Builds the complete HTTP router.
///
/// Routes:
/// - `GET /api/health`: liveness probe;
/// - `GET /api/sessions`: list of sessions;
/// - `PUT /api/sessions/{id}`: report the state of a session (token);
/// - `POST /api/hooks`: ingest a Claude Code hook event (token);
/// - `GET /api/events`: SSE stream of session events;
/// - any other `GET`/`HEAD`: static assets of the interface (`405` otherwise).
pub fn router(state: AppState) -> Router {
    // Write routes sit behind the bearer token check; reads stay open.
    let writes = Router::new()
        .route("/api/sessions/{id}", put(sessions::report))
        // Hook payloads embed tool inputs and outputs and may exceed axum's
        // 2 MiB default; a dropped event would leave a stale status.
        .route(
            "/api/hooks",
            post(hooks::ingest).layer(DefaultBodyLimit::max(HOOK_BODY_LIMIT)),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_token,
        ));

    Router::new()
        .route("/api/health", get(health))
        .route("/api/sessions", get(sessions::list))
        .route("/api/events", get(events::stream))
        .merge(writes)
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
