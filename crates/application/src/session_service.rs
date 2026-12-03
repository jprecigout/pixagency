//! Session use cases.

use std::num::NonZeroUsize;
use std::sync::Arc;

use async_trait::async_trait;
use pixagency_domain::{Clock, Session, SessionEvent, SessionId, SessionName, SessionRepository};
use tokio::sync::{broadcast, Mutex};

use crate::error::ApplicationError;
use crate::use_cases::{ReportSession, SessionUseCases};

/// Implementation of the [`SessionUseCases`] input port.
///
/// Implements the **Facade** pattern for the web layer, and the subject side
/// of the **Observer** pattern: each state change is broadcast as a
/// [`SessionEvent`] to every subscriber. Its collaborators are injected as
/// trait objects (**Dependency Injection**), so any adapter can be plugged in.
pub struct SessionService {
    repository: Arc<dyn SessionRepository>,
    clock: Arc<dyn Clock>,
    events: broadcast::Sender<SessionEvent>,
    /// Serialises reports: read, validation, save and publication form one
    /// critical section, so concurrent reports can neither bypass a
    /// transition rule nor publish events in a different order than stored.
    write_lock: Mutex<()>,
}

impl SessionService {
    /// Builds the service.
    ///
    /// `event_capacity` bounds the number of events buffered per subscriber;
    /// a slower subscriber misses older events and must resynchronise.
    pub fn new(
        repository: Arc<dyn SessionRepository>,
        clock: Arc<dyn Clock>,
        event_capacity: NonZeroUsize,
    ) -> Self {
        let (events, _) = broadcast::channel(event_capacity.get());
        Self {
            repository,
            clock,
            events,
            write_lock: Mutex::new(()),
        }
    }
}

#[async_trait]
impl SessionUseCases for SessionService {
    async fn list_sessions(&self) -> Result<Vec<Session>, ApplicationError> {
        Ok(self.repository.find_all().await?)
    }

    async fn report_session(&self, command: ReportSession) -> Result<Session, ApplicationError> {
        let id = SessionId::parse(command.id)?;
        let name = SessionName::parse(command.name)?;

        let _guard = self.write_lock.lock().await;
        // Read the clock inside the critical section so timestamps follow
        // the order in which reports are applied.
        let now = self.clock.now();
        let session = match self.repository.find_by_id(&id).await? {
            Some(mut existing) => {
                // Validate the transition first so a rejected report changes nothing.
                existing.change_status(command.status, now)?;
                existing.rename(name, now);
                existing
            }
            None => Session::new(id, name, command.status, now),
        };

        self.repository.save(session.clone()).await?;

        // A send error only means nobody is listening, which is not a failure.
        if self
            .events
            .send(SessionEvent::Upserted(session.clone()))
            .is_err()
        {
            tracing::debug!(session = %session.id(), "no subscriber for session event");
        }
        Ok(session)
    }

    fn subscribe(&self) -> broadcast::Receiver<SessionEvent> {
        self.events.subscribe()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use async_trait::async_trait;
    use chrono::{DateTime, Utc};
    use pixagency_domain::{DomainError, RepositoryError, SessionStatus};

    use super::*;

    /// Fake repository kept in memory for tests.
    #[derive(Default)]
    struct FakeRepository(Mutex<BTreeMap<SessionId, Session>>);

    #[async_trait]
    impl SessionRepository for FakeRepository {
        async fn find_all(&self) -> Result<Vec<Session>, RepositoryError> {
            Ok(self.0.lock().unwrap().values().cloned().collect())
        }

        async fn find_by_id(&self, id: &SessionId) -> Result<Option<Session>, RepositoryError> {
            Ok(self.0.lock().unwrap().get(id).cloned())
        }

        async fn save(&self, session: Session) -> Result<(), RepositoryError> {
            self.0.lock().unwrap().insert(session.id().clone(), session);
            Ok(())
        }
    }

    /// Clock frozen at the Unix epoch.
    struct FixedClock;

    impl Clock for FixedClock {
        fn now(&self) -> DateTime<Utc> {
            DateTime::UNIX_EPOCH
        }
    }

    fn service() -> SessionService {
        SessionService::new(
            Arc::new(FakeRepository::default()),
            Arc::new(FixedClock),
            NonZeroUsize::new(8).unwrap(),
        )
    }

    fn report(id: &str, status: SessionStatus) -> ReportSession {
        ReportSession {
            id: id.to_owned(),
            name: "Demo".to_owned(),
            status,
        }
    }

    #[tokio::test]
    async fn report_creates_then_updates_and_notifies() {
        let service = service();
        let mut events = service.subscribe();

        service
            .report_session(report("a", SessionStatus::Running))
            .await
            .unwrap();
        let updated = service
            .report_session(report("a", SessionStatus::Waiting))
            .await
            .unwrap();

        assert_eq!(updated.status(), SessionStatus::Waiting);
        assert_eq!(service.list_sessions().await.unwrap().len(), 1);
        let SessionEvent::Upserted(first) = events.recv().await.unwrap();
        assert_eq!(first.status(), SessionStatus::Running);
        let SessionEvent::Upserted(second) = events.recv().await.unwrap();
        assert_eq!(second.status(), SessionStatus::Waiting);
    }

    #[tokio::test]
    async fn forbidden_transition_is_rejected_without_side_effect() {
        let service = service();
        service
            .report_session(report("a", SessionStatus::Completed))
            .await
            .unwrap();
        let mut events = service.subscribe();

        let err = service
            .report_session(report("a", SessionStatus::Running))
            .await
            .unwrap_err();

        assert!(matches!(
            err,
            ApplicationError::Domain(DomainError::InvalidTransition { .. })
        ));
        let stored = service.list_sessions().await.unwrap();
        assert_eq!(stored[0].status(), SessionStatus::Completed);
        assert!(events.try_recv().is_err());
    }

    #[tokio::test]
    async fn concurrent_reports_cannot_bypass_lifecycle() {
        let service = Arc::new(service());
        service
            .report_session(report("a", SessionStatus::Running))
            .await
            .unwrap();

        // Many racing reports: once one stores `Completed`, a later
        // `Running` must be refused, never silently applied.
        let mut tasks = Vec::new();
        for i in 0..50 {
            let service = Arc::clone(&service);
            let status = if i % 2 == 0 {
                SessionStatus::Completed
            } else {
                SessionStatus::Running
            };
            tasks.push(tokio::spawn(async move {
                service.report_session(report("a", status)).await.is_ok()
            }));
        }
        for task in tasks {
            task.await.unwrap();
        }
        let stored = service.list_sessions().await.unwrap();
        assert_eq!(stored[0].status(), SessionStatus::Completed);
    }

    #[tokio::test]
    async fn invalid_id_is_rejected() {
        let err = service()
            .report_session(report("bad id", SessionStatus::Running))
            .await
            .unwrap_err();
        assert!(matches!(
            err,
            ApplicationError::Domain(DomainError::InvalidSessionId(_))
        ));
    }
}
