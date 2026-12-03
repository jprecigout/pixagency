//! Volatile session storage.

use std::collections::BTreeMap;

use async_trait::async_trait;
use pixagency_domain::{RepositoryError, Session, SessionId, SessionRepository};
use tokio::sync::RwLock;

/// [`SessionRepository`] adapter keeping sessions in memory.
///
/// Implements the **Repository** pattern (as an **Adapter** of the domain
/// port). Data is lost on restart; a persistent adapter can replace it
/// without touching the other layers.
#[derive(Debug, Default)]
pub struct InMemorySessionRepository {
    // A BTreeMap keeps sessions ordered by id, as required by `find_all`.
    sessions: RwLock<BTreeMap<SessionId, Session>>,
}

impl InMemorySessionRepository {
    /// Creates an empty repository.
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl SessionRepository for InMemorySessionRepository {
    async fn find_all(&self) -> Result<Vec<Session>, RepositoryError> {
        Ok(self.sessions.read().await.values().cloned().collect())
    }

    async fn find_by_id(&self, id: &SessionId) -> Result<Option<Session>, RepositoryError> {
        Ok(self.sessions.read().await.get(id).cloned())
    }

    async fn save(&self, session: Session) -> Result<(), RepositoryError> {
        self.sessions
            .write()
            .await
            .insert(session.id().clone(), session);
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use chrono::DateTime;
    use pixagency_domain::{SessionName, SessionStatus};

    use super::*;

    fn session(id: &str, status: SessionStatus) -> Session {
        Session::new(
            SessionId::parse(id).unwrap(),
            SessionName::parse("Demo").unwrap(),
            status,
            DateTime::UNIX_EPOCH,
        )
    }

    #[tokio::test]
    async fn save_replaces_and_find_all_is_ordered() {
        let repo = InMemorySessionRepository::new();
        repo.save(session("b", SessionStatus::Running))
            .await
            .unwrap();
        repo.save(session("a", SessionStatus::Running))
            .await
            .unwrap();
        repo.save(session("b", SessionStatus::Failed))
            .await
            .unwrap();

        let all = repo.find_all().await.unwrap();
        let ids: Vec<_> = all.iter().map(|s| s.id().as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(all[1].status(), SessionStatus::Failed);

        let missing = SessionId::parse("z").unwrap();
        assert!(repo.find_by_id(&missing).await.unwrap().is_none());
    }
}
