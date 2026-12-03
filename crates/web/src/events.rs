//! Server-Sent Events stream (see ADR 0002).

use std::convert::Infallible;

use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::{stream, Stream, StreamExt};
use pixagency_domain::SessionEvent;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;
use tokio_stream::wrappers::BroadcastStream;

use crate::AppState;

/// SSE event name carrying a [`SessionEvent`] as JSON.
const SESSION_EVENT: &str = "session";

/// SSE event name asking the client to reload the full list.
const RESYNC_EVENT: &str = "resync";

/// `GET /api/events`: subscribes the client to session events.
///
/// This connection is an observer in the **Observer** pattern. The stream
/// opens with a `resync` event, so a client never misses what changed before
/// its subscription; it receives another `resync` whenever it falls behind.
pub(crate) async fn stream(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    // Subscribe before sending the first resync: nothing can slip in between.
    let updates = BroadcastStream::new(state.service.subscribe()).map(|item| {
        Ok(match item {
            Ok(event) => to_sse(&event),
            Err(BroadcastStreamRecvError::Lagged(missed)) => {
                tracing::warn!(missed, "sse client lagged behind");
                resync()
            }
        })
    });
    let events = stream::once(async { Ok(resync()) })
        .chain(updates)
        // End the stream on shutdown; the client reconnects to the next instance.
        .take_until(state.shutdown.cancelled_owned());
    // Keep-alive comments stop proxies from closing idle connections.
    Sse::new(events).keep_alive(KeepAlive::default())
}

/// Serializes a domain event; falls back to `resync` if serialization fails.
fn to_sse(event: &SessionEvent) -> Event {
    Event::default()
        .event(SESSION_EVENT)
        .json_data(event)
        .unwrap_or_else(|error| {
            tracing::error!(%error, "failed to serialize session event");
            resync()
        })
}

/// Builds the event telling the client to reload `GET /api/sessions`.
fn resync() -> Event {
    Event::default().event(RESYNC_EVENT).data("")
}
