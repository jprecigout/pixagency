/**
 * HTTP client for the Pixagency API.
 *
 * Implements the Adapter pattern: the rest of the interface only knows these
 * functions, never the URLs or the transport (see docs/api.md).
 * @module api
 */

/** First reconnection delay after the stream is closed for good, in ms. */
const MIN_RETRY_MS = 1000;
/** Upper bound of the exponential reconnection delay, in ms. */
const MAX_RETRY_MS = 30000;

/**
 * Fetches every session.
 * @returns {Promise<Array<{id: string, name: string, status: string, updated_at: string}>>}
 * @throws {Error} When the network fails or the server answers with a non-2xx status.
 */
export async function fetchSessions() {
  const response = await fetch("/api/sessions");
  if (!response.ok) {
    throw new Error(`GET /api/sessions failed: ${response.status}`);
  }
  const data = await response.json();
  if (!Array.isArray(data)) {
    throw new Error("GET /api/sessions did not return a list");
  }
  // Drop malformed entries rather than breaking the whole view.
  return data.filter(isSession);
}

/**
 * Tells whether a value has the shape of a Session sent by the API.
 * @param {unknown} value
 * @returns {boolean}
 */
function isSession(value) {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    typeof value.status === "string" &&
    typeof value.updated_at === "string"
  );
}

/**
 * Opens the Server-Sent Events stream (ADR 0002) and keeps it open.
 *
 * EventSource retries by itself after a network drop, but gives up (state
 * CLOSED) after an HTTP error such as a 502 from a proxy during a restart.
 * In that case a new source is created with an exponential backoff.
 *
 * @param {object} handlers Callbacks invoked by the stream.
 * @param {(session: object) => void} handlers.onSession Called for each updated session.
 * @param {() => void} handlers.onResync Called when the list must be reloaded
 *   (sent by the server on every connection and after missed events).
 * @param {(online: boolean) => void} handlers.onConnectionChange Called when the link opens or drops.
 * @returns {{close: () => void}} Handle stopping the stream for good.
 */
export function subscribeToEvents({ onSession, onResync, onConnectionChange }) {
  let source = null;
  let retryDelay = MIN_RETRY_MS;
  let retryTimer = null;
  let closed = false;

  /** Creates the EventSource and wires its listeners. */
  function connect() {
    source = new EventSource("/api/events");
    source.addEventListener("open", () => {
      retryDelay = MIN_RETRY_MS;
      onConnectionChange(true);
    });
    source.addEventListener("error", () => {
      onConnectionChange(false);
      if (source.readyState === EventSource.CLOSED && !closed) {
        // The browser will not retry: schedule a fresh connection ourselves.
        retryTimer = setTimeout(connect, retryDelay);
        retryDelay = Math.min(retryDelay * 2, MAX_RETRY_MS);
      }
    });
    source.addEventListener("session", (message) => {
      let event;
      try {
        event = JSON.parse(message.data);
      } catch (error) {
        console.error("invalid session event", error);
        return;
      }
      if (event?.type === "upserted" && isSession(event.session)) {
        onSession(event.session);
      }
    });
    source.addEventListener("resync", () => onResync());
  }

  connect();
  return {
    close() {
      closed = true;
      clearTimeout(retryTimer);
      source?.close();
    },
  };
}
