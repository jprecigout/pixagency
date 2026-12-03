/**
 * Client-side state of the sessions.
 * @module store
 */

/**
 * Converts an API timestamp to milliseconds; invalid dates count as oldest.
 * @param {string} timestamp RFC 3339 date.
 * @returns {number}
 */
function toMillis(timestamp) {
  const millis = Date.parse(timestamp);
  return Number.isNaN(millis) ? -Infinity : millis;
}

/**
 * Keeps the most recent version of each session.
 *
 * Implements the Observer pattern: views subscribe to the store and are
 * notified after every change, so data and rendering stay decoupled.
 */
export class SessionStore {
  /** Creates an empty store. */
  constructor() {
    /** @type {Map<string, object>} Sessions indexed by id. */
    this.sessions = new Map();
    /** @type {Set<(sessions: object[]) => void>} Registered observers. */
    this.listeners = new Set();
  }

  /**
   * Registers an observer called with the sorted session list.
   * @param {(sessions: object[]) => void} listener
   * @returns {() => void} Function removing the observer.
   */
  subscribe(listener) {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  /**
   * Merges a full snapshot from the API (initial load or resync).
   *
   * A snapshot may be older than events received while it was in flight, so
   * each session keeps whichever version has the latest `updated_at`.
   * @param {object[]} sessions
   */
  mergeSnapshot(sessions) {
    sessions.forEach((session) => this.keepNewest(session));
    this.notify();
  }

  /**
   * Inserts or updates one session received live.
   * @param {object} session
   */
  upsert(session) {
    this.keepNewest(session);
    this.notify();
  }

  /**
   * Stores `session` unless a more recent version is already known.
   * @param {object} session
   */
  keepNewest(session) {
    const current = this.sessions.get(session.id);
    if (!current || toMillis(session.updated_at) >= toMillis(current.updated_at)) {
      this.sessions.set(session.id, session);
    }
  }

  /** Calls every observer with the sessions sorted by id, in the API's byte order. */
  notify() {
    const sorted = [...this.sessions.values()].sort((a, b) =>
      a.id < b.id ? -1 : a.id > b.id ? 1 : 0,
    );
    this.listeners.forEach((listener) => listener(sorted));
  }
}
