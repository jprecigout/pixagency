//! Endpoint receiving Claude Code HTTP hooks (ADR 0005).

use axum::extract::rejection::JsonRejection;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use pixagency_application::{HookEvent, HookOutcome};
use serde::Deserialize;

use crate::error::ApiError;
use crate::AppState;

/// Fields read from the JSON sent by a Claude Code hook.
///
/// Claude Code sends many more fields (`transcript_path`, `tool_input`…);
/// they are ignored so new fields never break the endpoint.
#[derive(Debug, Deserialize)]
pub(crate) struct HookPayload {
    session_id: String,
    hook_event_name: String,
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    notification_type: Option<String>,
}

/// `POST /api/hooks`: ingests one hook event.
///
/// Answers `204 No Content` (an empty 2xx body, which Claude Code treats as a
/// plain success) for every readable event, including ignored or rejected
/// ones: a monitoring tool must never disturb the session it watches.
pub(crate) async fn ingest(
    State(state): State<AppState>,
    payload: Result<Json<HookPayload>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(payload) = payload?;
    let event = HookEvent {
        session_id: payload.session_id,
        event_name: payload.hook_event_name,
        cwd: payload.cwd,
        notification_type: payload.notification_type,
    };
    let event_name = event.event_name.clone();
    match state.service.ingest_hook(event).await? {
        HookOutcome::Applied(session) => {
            tracing::debug!(session = %session.id(), event = %event_name, status = %session.status(), "hook applied");
        }
        HookOutcome::Ignored => tracing::trace!(event = %event_name, "hook ignored"),
        // Expected now and then (e.g. `StopFailure` then `SessionEnd`), so not a warning.
        HookOutcome::Rejected(error) => {
            tracing::info!(event = %event_name, %error, "hook rejected");
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
