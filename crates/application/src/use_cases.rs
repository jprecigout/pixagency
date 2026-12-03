//! Input port of the application: what the outside world may ask.

use async_trait::async_trait;
use pixagency_domain::{Session, SessionEvent, SessionStatus};
use tokio::sync::broadcast;

use crate::error::ApplicationError;

/// Command describing the latest known state of a session.
#[derive(Debug, Clone)]
pub struct ReportSession {
    /// Raw identifier, validated by the domain.
    pub id: String,
    /// Raw display name, validated by the domain.
    pub name: String,
    /// Reported status.
    pub status: SessionStatus,
}

/// Session use cases, as seen by driving adapters (the web layer).
///
/// This trait is the *input port* of the hexagonal architecture: callers
/// depend on it, never on [`crate::SessionService`], so they can be tested
/// with a fake and the implementation can change freely.
#[async_trait]
pub trait SessionUseCases: Send + Sync {
    /// Lists every known session, ordered by identifier.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::Repository`] when the storage fails.
    async fn list_sessions(&self) -> Result<Vec<Session>, ApplicationError>;

    /// Creates the session or updates its name and status, then notifies
    /// subscribers. Repeating the same report is idempotent.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::Domain`] for an invalid id, name or status
    /// transition, and [`ApplicationError::Repository`] when the storage fails.
    async fn report_session(&self, command: ReportSession) -> Result<Session, ApplicationError>;

    /// Subscribes to every future [`SessionEvent`].
    ///
    /// A subscriber that falls behind receives a `Lagged` error and must
    /// reload the full list.
    fn subscribe(&self) -> broadcast::Receiver<SessionEvent>;
}
