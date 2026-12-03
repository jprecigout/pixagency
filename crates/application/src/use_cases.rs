//! Input port of the application: what the outside world may ask.

use async_trait::async_trait;
use pixagency_domain::{DomainError, Session, SessionEvent, SessionStatus};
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

/// Raw Claude Code hook event, as received from the hook (ADR 0005).
#[derive(Debug, Clone)]
pub struct HookEvent {
    /// Claude Code session identifier (`session_id`).
    pub session_id: String,
    /// Name of the hook event (`hook_event_name`), e.g. `Stop`.
    pub event_name: String,
    /// Working directory of the session (`cwd`), used for the display name.
    pub cwd: Option<String>,
    /// Kind of notification (`notification_type`), for `Notification` events.
    pub notification_type: Option<String>,
}

/// Result of ingesting a hook event.
///
/// Rejections are outcomes, not errors: a hook must never disturb Claude, so
/// the caller acknowledges every readable event and only logs problems.
#[derive(Debug)]
pub enum HookOutcome {
    /// The session was created or updated.
    Applied(Session),
    /// The event does not affect the status.
    Ignored,
    /// The event broke a business rule (invalid id, forbidden transition).
    Rejected(DomainError),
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

    /// Translates a Claude Code hook event into a status change and applies it.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::Repository`] when the storage fails; every
    /// business problem is reported as [`HookOutcome::Rejected`] instead.
    async fn ingest_hook(&self, event: HookEvent) -> Result<HookOutcome, ApplicationError>;

    /// Subscribes to every future [`SessionEvent`].
    ///
    /// A subscriber that falls behind receives a `Lagged` error and must
    /// reload the full list.
    fn subscribe(&self) -> broadcast::Receiver<SessionEvent>;
}
