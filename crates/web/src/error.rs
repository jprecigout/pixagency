//! Translation of errors into HTTP responses.

use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use pixagency_application::ApplicationError;
use pixagency_domain::DomainError;
use serde::Serialize;

/// HTTP-facing error.
///
/// Implements the **Adapter** pattern between the application errors (or a
/// malformed request) and the HTTP protocol: each kind maps to one status
/// code, and every error body has the same `{"error": "..."}` shape.
#[derive(Debug)]
pub enum ApiError {
    /// A use case failed.
    Application(ApplicationError),
    /// The request body could not be decoded (bad JSON, unknown status…).
    Rejected(JsonRejection),
}

impl From<ApplicationError> for ApiError {
    fn from(error: ApplicationError) -> Self {
        Self::Application(error)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::Rejected(rejection)
    }
}

/// JSON body of an error response.
#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Rejected(rejection) => (rejection.status(), rejection.body_text()),
            Self::Application(ApplicationError::Domain(error)) => {
                let status = match error {
                    DomainError::InvalidTransition { .. } => StatusCode::CONFLICT,
                    _ => StatusCode::UNPROCESSABLE_ENTITY,
                };
                (status, error.to_string())
            }
            Self::Application(ApplicationError::Repository(error)) => {
                // Storage details stay in the logs, never in the response.
                tracing::error!(%error, "repository failure");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal error".to_owned(),
                )
            }
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}
