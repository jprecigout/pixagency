/**
 * Entry point and composition root of the interface: wires the API adapter,
 * the store and the views, and owns the loading logic.
 * @module main
 */

import { fetchSessions, subscribeToEvents } from "./api.js";
import { OfficeView } from "./office.js";
import { SessionStore } from "./store.js";
import {
  onRetry,
  renderCounters,
  renderSessions,
  setupViewToggle,
  showConnection,
  showLoadError,
  showLoaded,
  showLoading,
} from "./view.js";

const store = new SessionStore();
const office = new OfficeView(
  document.getElementById("office"),
  document.getElementById("desk-labels"),
  document.getElementById("tooltip"),
  document.getElementById("office-empty"),
);

/** Number of the latest reload; older responses are ignored. */
let latestReload = 0;

/**
 * Fetches the full list and merges it into the store.
 * Concurrent calls are allowed: only the most recent response is applied.
 */
async function reload() {
  const ticket = ++latestReload;
  try {
    const sessions = await fetchSessions();
    if (ticket !== latestReload) return;
    store.mergeSnapshot(sessions);
    showLoaded();
  } catch (error) {
    if (ticket !== latestReload) return;
    console.error(error);
    showLoadError();
  }
}

// Every view observes the same store.
store.subscribe((sessions) => office.update(sessions));
store.subscribe(renderSessions);
store.subscribe(renderCounters);
setupViewToggle();
onRetry(() => {
  showLoading();
  reload();
});

// Load immediately, independently of the live stream.
showLoading();
reload();

// The server sends "resync" on each (re)connection and after missed events.
subscribeToEvents({
  onSession: (session) => store.upsert(session),
  onResync: reload,
  onConnectionChange: showConnection,
});
