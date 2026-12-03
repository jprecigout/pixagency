/**
 * Texts shared by every view of the sessions.
 * @module labels
 */

/** French labels displayed for each status sent by the API. */
export const STATUS_LABELS = {
  starting: "Démarrage",
  running: "Au travail",
  waiting: "En attente",
  completed: "Terminée",
  failed: "En erreur",
};

/** Statuses in display order (counters, whiteboard). */
export const STATUS_ORDER = ["running", "waiting", "starting", "failed", "completed"];

const timeFormat = new Intl.DateTimeFormat("fr-FR", { dateStyle: "short", timeStyle: "medium" });

/**
 * Returns the label of a status, or the raw value for an unknown one.
 * @param {string} status
 * @returns {string}
 */
export function statusLabel(status) {
  return STATUS_LABELS[status] ?? status;
}

/**
 * Formats a timestamp; an invalid value is shown as-is instead of throwing.
 * @param {string} timestamp RFC 3339 date.
 * @returns {string}
 */
export function formatTime(timestamp) {
  const date = new Date(timestamp);
  return Number.isNaN(date.getTime()) ? timestamp : timeFormat.format(date);
}

/**
 * Short name of a session: the folder part of `"<folder> · <id>"`.
 * @param {string} name
 * @returns {string}
 */
export function shortName(name) {
  return name.split(" · ")[0];
}
