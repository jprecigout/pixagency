/**
 * DOM part of the dashboard: status counters, list view, messages and the
 * switch between the office and the list. Knows the markup, not the data
 * source.
 *
 * Text is always set with textContent on nodes cloned from a <template>
 * (Template pattern), so data coming from the API can never inject HTML.
 * @module view
 */

import { formatTime, statusLabel, STATUS_ORDER } from "./labels.js";

const list = document.getElementById("sessions");
const empty = document.getElementById("empty");
const feedback = document.getElementById("feedback");
const retryButton = document.getElementById("retry");
const connection = document.getElementById("connection");
const counters = document.getElementById("counters");
const toggle = document.getElementById("toggle-view");
const officeView = document.getElementById("office-view");
const listView = document.getElementById("list-view");
const template = document.getElementById("session-template");

/** Set once a snapshot was loaded, so "no session" is never shown too early. */
let loaded = false;

/**
 * Builds the card of one session (list view).
 * @param {object} session
 * @returns {HTMLElement}
 */
function sessionCard(session) {
  const card = template.content.firstElementChild.cloneNode(true);
  card.dataset.status = session.status;
  card.querySelector(".session-name").textContent = session.name;
  card.querySelector(".session-status").textContent = statusLabel(session.status);
  const time = card.querySelector(".session-time");
  time.dateTime = session.updated_at;
  time.textContent = formatTime(session.updated_at);
  return card;
}

/**
 * Renders the list view (observer of the store).
 * @param {object[]} sessions Sessions sorted by id.
 */
export function renderSessions(sessions) {
  list.replaceChildren(...sessions.map(sessionCard));
  empty.hidden = !loaded || sessions.length > 0;
}

/**
 * Renders the counters of the header: total, then one per status (observer
 * of the store).
 * @param {object[]} sessions
 */
export function renderCounters(sessions) {
  const chip = (label, value, status) => {
    const item = document.createElement("li");
    item.className = "chip";
    if (status) item.dataset.status = status;
    const name = document.createElement("span");
    name.textContent = label;
    const number = document.createElement("strong");
    number.textContent = String(value);
    item.append(name, number);
    return item;
  };
  const chips = [chip("Toutes", sessions.length)];
  STATUS_ORDER.forEach((status) => {
    const n = sessions.filter((s) => s.status === status).length;
    if (n > 0) chips.push(chip(statusLabel(status), n, status));
  });
  counters.replaceChildren(...chips);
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
  connection.textContent = online ? "En direct" : "Reconnexion…";
  connection.classList.toggle("online", online);
  connection.classList.toggle("offline", !online);
}

/** Key under which the chosen view is remembered in this browser. */
const VIEW_KEY = "pixagency.view";

/**
 * Shows the office or the list view and remembers the choice.
 * @param {"office" | "list"} view
 */
function showView(view) {
  const office = view === "office";
  officeView.hidden = !office;
  listView.hidden = office;
  toggle.textContent = office ? "Vue liste" : "Vue bureau";
  toggle.setAttribute("aria-pressed", String(!office));
  try {
    localStorage.setItem(VIEW_KEY, view);
  } catch {
    // Storage may be unavailable (private mode): the choice is just not kept.
  }
}

/** Wires the office / list switch and restores the last choice. */
export function setupViewToggle() {
  let saved = "office";
  try {
    saved = localStorage.getItem(VIEW_KEY) === "list" ? "list" : "office";
  } catch {
    // Same as above: fall back to the office.
  }
  showView(saved);
  toggle.addEventListener("click", () => showView(listView.hidden ? "list" : "office"));
}
