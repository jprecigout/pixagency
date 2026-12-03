//! Error types raised by the domain layer and its ports.

use thiserror::Error;

use crate::session::SessionStatus;

/// Business rule violations detected by the domain model.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    /// The given session identifier does not respect the allowed format.
    /// Holds a truncated preview of the rejected input.
    #[error("invalid session id: {0}")]
    InvalidSessionId(String),

    /// The given session name is empty or too long.
    /// Holds a truncated preview of the rejected input.
    #[error("invalid session name: {0}")]
    InvalidSessionName(String),

    /// The requested status change is not allowed by the session lifecycle.
    #[error("invalid status transition from {from} to {to}")]
    InvalidTransition {
        /// Current status of the session.
        from: SessionStatus,
        /// Status that was requested.
        to: SessionStatus,
    },
}

/// Failure reported by a [`crate::SessionRepository`] implementation.
///
/// The message is opaque on purpose: the domain must not know the storage
/// technology behind the port.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("repository failure: {0}")]
pub struct RepositoryError(pub String);
