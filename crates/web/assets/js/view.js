/**
 * DOM rendering of the dashboard. Knows the markup, not the data source.
 *
 * Text is always set with textContent on nodes cloned from a <template>
 * (Template pattern), so data coming from the API can never inject HTML.
 * @module view
 */

/** French labels displayed for each status sent by the API. */
const STATUS_LABELS = {
  starting: "Démarrage",
  running: "En cours",
  waiting: "En attente",
  completed: "Terminée",
  failed: "En erreur",
};

const list = document.getElementById("sessions");
const empty = document.getElementById("empty");
const feedback = document.getElementById("feedback");
const retryButton = document.getElementById("retry");
const connection = document.getElementById("connection");
const template = document.getElementById("session-template");
const timeFormat = new Intl.DateTimeFormat("fr-FR", { dateStyle: "short", timeStyle: "medium" });

/** Set once a snapshot was loaded, so "no session" is never shown too early. */
let loaded = false;

/**
 * Formats a timestamp; an invalid value is shown as-is instead of breaking the list.
 * @param {string} timestamp
 * @returns {string}
 */
function formatTime(timestamp) {
  const date = new Date(timestamp);
  return Number.isNaN(date.getTime()) ? timestamp : timeFormat.format(date);
}

/**
 * Builds the card of one session.
 * @param {object} session
 * @returns {HTMLElement}
 */
function sessionCard(session) {
  const card = template.content.firstElementChild.cloneNode(true);
  card.dataset.status = session.status;
  card.querySelector(".session-name").textContent = session.name;
  card.querySelector(".session-status").textContent =
    STATUS_LABELS[session.status] ?? session.status;
  const time = card.querySelector(".session-time");
  time.dateTime = session.updated_at;
  time.textContent = formatTime(session.updated_at);
  return card;
}

/**
 * Renders the session list (observer of the store).
 * @param {object[]} sessions Sessions sorted by id.
 */
export function renderSessions(sessions) {
  list.replaceChildren(...sessions.map(sessionCard));
  empty.hidden = !loaded || sessions.length > 0;
}

/** Shows that the list is being fetched. */
export function showLoading() {
  feedback.textContent = "Chargement des sessions…";
  feedback.hidden = false;
  retryButton.hidden = true;
}

/** Marks the list as loaded and hides any loading or error message. */
export function showLoaded() {
  loaded = true;
  feedback.hidden = true;
  retryButton.hidden = true;
  empty.hidden = list.childElementCount > 0;
}

/** Shows that loading failed and offers to retry. */
export function showLoadError() {
  feedback.textContent = "Impossible de charger les sessions.";
  feedback.hidden = false;
  retryButton.hidden = false;
}

/**
 * Registers the action of the "retry" button.
 * @param {() => void} handler
 */
export function onRetry(handler) {
  retryButton.addEventListener("click", handler);
}

/**
 * Shows whether the live stream is connected.
 * @param {boolean} online
 */
export function showConnection(online) {
  connection.textContent = online ? "En direct" : "Déconnecté, reconnexion…";
  connection.classList.toggle("online", online);
  connection.classList.toggle("offline", !online);
}
