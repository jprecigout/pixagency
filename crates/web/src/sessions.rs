//! REST handlers for sessions.

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::Json;
use pixagency_application::ReportSession;
use pixagency_domain::{Session, SessionStatus};
use serde::Deserialize;

use crate::error::ApiError;
use crate::AppState;

/// Body of `PUT /api/sessions/{id}`.
#[derive(Debug, Deserialize)]
pub(crate) struct ReportBody {
    name: String,
    status: SessionStatus,
}

/// `GET /api/sessions`: returns every session ordered by id.
pub(crate) async fn list(State(state): State<AppState>) -> Result<Json<Vec<Session>>, ApiError> {
    Ok(Json(state.service.list_sessions().await?))
}

/// `PUT /api/sessions/{id}`: creates or updates a session (idempotent).
///
/// The body is taken as a `Result` so decoding failures are reported with the
/// same JSON error shape as business errors.
pub(crate) async fn report(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Result<Json<ReportBody>, JsonRejection>,
) -> Result<Json<Session>, ApiError> {
    let Json(body) = body?;
    let command = ReportSession {
        id,
        name: body.name,
        status: body.status,
    };
    Ok(Json(state.service.report_session(command).await?))
}
