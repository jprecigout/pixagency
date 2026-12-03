//! Domain events published when sessions change.

use serde::Serialize;

use crate::session::Session;

/// Notification emitted each time the state of a session changes.
///
/// Events are the messages of the **Observer** pattern: the application
/// publishes them and every subscriber (for example an SSE connection)
/// receives them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", content = "session", rename_all = "snake_case")]
pub enum SessionEvent {
    /// A session was created or its state was updated.
    Upserted(Session),
}
