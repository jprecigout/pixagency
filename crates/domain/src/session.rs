//! The session aggregate and its value objects.

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::DomainError;

/// Maximum length, in characters, of a session identifier.
const MAX_ID_LEN: usize = 128;

/// Maximum length, in characters, of a session name.
const MAX_NAME_LEN: usize = 200;

/// Number of characters of a rejected input echoed back in errors.
const PREVIEW_LEN: usize = 64;

/// Shortens a rejected input so errors and logs stay small whatever the client sent.
fn preview(value: &str) -> String {
    let mut chars = value.chars();
    let mut shown: String = chars.by_ref().take(PREVIEW_LEN).collect();
    if chars.next().is_some() {
        shown.push('…');
    }
    shown
}

/// Unique identifier of a monitored Claude session.
///
/// Implements the **Newtype** pattern: a validated identifier cannot be
/// confused with any other string, and an invalid one cannot be built.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct SessionId(String);

impl SessionId {
    /// Builds an identifier made of 1 to 128 ASCII letters, digits, `-`, `_` or `.`.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidSessionId`] when the value is empty, too
    /// long or contains a forbidden character.
    ///
    /// # Examples
    ///
    /// ```
    /// use pixagency_domain::SessionId;
    ///
    /// assert!(SessionId::parse("session_01").is_ok());
    /// assert!(SessionId::parse("bad id").is_err());
    /// ```
    pub fn parse(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        // Restricting the charset keeps ids safe to embed in URLs and logs.
        let valid_chars = value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if value.is_empty() || value.len() > MAX_ID_LEN || !valid_chars {
            return Err(DomainError::InvalidSessionId(preview(&value)));
        }
        Ok(Self(value))
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Human readable label of a session.
///
/// Implements the **Newtype** pattern to guarantee a trimmed, non-empty and
/// bounded name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct SessionName(String);

impl SessionName {
    /// Builds a name from 1 to 200 characters once surrounding whitespace is removed.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidSessionName`] when the trimmed value is
    /// empty or too long.
    pub fn parse(value: impl AsRef<str>) -> Result<Self, DomainError> {
        let trimmed = value.as_ref().trim();
        if trimmed.is_empty() || trimmed.chars().count() > MAX_NAME_LEN {
            return Err(DomainError::InvalidSessionName(preview(trimmed)));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Returns the name as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Lifecycle state of a session.
///
/// Together with [`Session::change_status`] this implements a simplified
/// **State** pattern: the allowed transitions are encoded in one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    /// The session is booting.
    Starting,
    /// The agent is actively working.
    Running,
    /// The agent waits for a user input or an approval.
    Waiting,
    /// The session ended successfully.
    Completed,
    /// The session ended with an error.
    Failed,
}

impl SessionStatus {
    /// Tells whether the session has ended.
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed)
    }

    /// Tells whether moving from `self` to `next` respects the lifecycle.
    ///
    /// Any move is allowed except jumping straight from one terminal status
    /// to the other (`Completed` <-> `Failed`): an ended session may keep its
    /// status (repeated report) or resume with any active status, as Claude
    /// Code sessions do after an API error or a `--resume` (ADR 0005).
    pub fn can_transition_to(self, next: Self) -> bool {
        next == self || !self.is_terminal() || !next.is_terminal()
    }
}

impl fmt::Display for SessionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Completed => "completed",
            Self::Failed => "failed",
        };
        f.write_str(label)
    }
}

/// A monitored Claude session (aggregate root).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Session {
    id: SessionId,
    name: SessionName,
    status: SessionStatus,
    updated_at: DateTime<Utc>,
}

impl Session {
    /// Creates a new session observed at `now`.
    pub fn new(
        id: SessionId,
        name: SessionName,
        status: SessionStatus,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            name,
            status,
            updated_at: now,
        }
    }

    /// Returns the session identifier.
    pub fn id(&self) -> &SessionId {
        &self.id
    }

    /// Returns the session name.
    pub fn name(&self) -> &SessionName {
        &self.name
    }

    /// Returns the current status.
    pub fn status(&self) -> SessionStatus {
        self.status
    }

    /// Returns the instant of the last change.
    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    /// Renames the session and records the change time.
    pub fn rename(&mut self, name: SessionName, now: DateTime<Utc>) {
        self.name = name;
        self.updated_at = now;
    }

    /// Moves the session to `next` if the lifecycle allows it.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidTransition`] when the transition is
    /// forbidden; the session is then left unchanged.
    pub fn change_status(
        &mut self,
        next: SessionStatus,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if !self.status.can_transition_to(next) {
            return Err(DomainError::InvalidTransition {
                from: self.status,
                to: next,
            });
        }
        self.status = next;
        self.updated_at = now;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn sample(status: SessionStatus) -> Session {
        Session::new(
            SessionId::parse("s-1").unwrap(),
            SessionName::parse("Demo").unwrap(),
            status,
            DateTime::UNIX_EPOCH,
        )
    }

    #[test]
    fn session_id_rejects_invalid_values() {
        assert!(SessionId::parse("").is_err());
        assert!(SessionId::parse("with space").is_err());
        assert!(SessionId::parse("a/b").is_err());
        assert!(SessionId::parse("x".repeat(MAX_ID_LEN + 1)).is_err());
        assert!(SessionId::parse("x".repeat(MAX_ID_LEN)).is_ok());
    }

    #[test]
    fn session_name_is_trimmed_and_bounded() {
        assert_eq!(SessionName::parse("  hi ").unwrap().as_str(), "hi");
        assert!(SessionName::parse("   ").is_err());
        assert!(SessionName::parse("é".repeat(MAX_NAME_LEN)).is_ok());
        assert!(SessionName::parse("é".repeat(MAX_NAME_LEN + 1)).is_err());
    }

    #[test]
    fn active_session_can_move_to_any_status() {
        let mut session = sample(SessionStatus::Running);
        let later = DateTime::UNIX_EPOCH + chrono::Duration::seconds(5);
        session
            .change_status(SessionStatus::Waiting, later)
            .unwrap();
        assert_eq!(session.status(), SessionStatus::Waiting);
        assert_eq!(session.updated_at(), later);
    }

    #[test]
    fn ended_session_can_resume_but_not_switch_terminal_status() {
        let mut session = sample(SessionStatus::Completed);
        let err = session
            .change_status(SessionStatus::Failed, DateTime::UNIX_EPOCH)
            .unwrap_err();
        assert_eq!(
            err,
            DomainError::InvalidTransition {
                from: SessionStatus::Completed,
                to: SessionStatus::Failed
            }
        );
        assert_eq!(session.status(), SessionStatus::Completed);
        session
            .change_status(SessionStatus::Running, DateTime::UNIX_EPOCH)
            .unwrap();
        assert_eq!(session.status(), SessionStatus::Running);
    }

    #[test]
    fn ended_session_accepts_same_status_again() {
        let mut session = sample(SessionStatus::Failed);
        session
            .change_status(SessionStatus::Failed, DateTime::UNIX_EPOCH)
            .unwrap();
        assert_eq!(session.status(), SessionStatus::Failed);
    }

    #[test]
    fn errors_truncate_long_inputs() {
        let DomainError::InvalidSessionId(shown) = SessionId::parse("!".repeat(1000)).unwrap_err()
        else {
            panic!("unexpected error kind");
        };
        assert!(shown.chars().count() <= 65);
    }

    #[test]
    fn session_serializes_to_flat_json() {
        let json = serde_json::to_value(sample(SessionStatus::Waiting)).unwrap();
        assert_eq!(json["id"], "s-1");
        assert_eq!(json["name"], "Demo");
        assert_eq!(json["status"], "waiting");
    }
}
