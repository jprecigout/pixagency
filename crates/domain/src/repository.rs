//! Persistence port for sessions.

use async_trait::async_trait;

use crate::error::RepositoryError;
use crate::session::{Session, SessionId};

/// Storage abstraction for [`Session`] aggregates.
///
/// Implements the **Repository** pattern: the application manipulates
/// sessions as an in-memory collection and never knows the actual storage.
/// Concrete adapters live in the infrastructure crate.
#[async_trait]
pub trait SessionRepository: Send + Sync {
    /// Returns every known session, ordered by identifier.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError`] when the underlying storage fails.
    async fn find_all(&self) -> Result<Vec<Session>, RepositoryError>;

    /// Returns the session with the given identifier, if any.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError`] when the underlying storage fails.
    async fn find_by_id(&self, id: &SessionId) -> Result<Option<Session>, RepositoryError>;

    /// Inserts the session or replaces the one with the same identifier.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError`] when the underlying storage fails.
    async fn save(&self, session: Session) -> Result<(), RepositoryError>;
}
