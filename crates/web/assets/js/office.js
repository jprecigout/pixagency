/**
 * Pixel-art office: one desk per session, the character at the desk shows
 * the session status (ADR 0006).
 *
 * The scene is drawn on a canvas at a small logical resolution, then scaled
 * by an integer factor so pixels stay sharp. A game loop redraws it only when
 * the animation frame, the data or the size changes. Desk labels are HTML
 * buttons laid over the canvas: crisp text at any scale, and keyboard and
 * screen-reader access to each session.
 * @module office
 */

import { formatTime, shortName, statusLabel, STATUS_ORDER } from "./labels.js";
import {
  bubble,
  character,
  coffeeCorner,
  COLORS,
  desk,
  lookFor,
  monitor,
  plant,
  STATUS_COLORS,
} from "./sprites.js";

/** Height of the wall at the top of the room, in logical pixels. */
const WALL_H = 44;
/** Size of the area given to one desk, in logical pixels. */
const CELL = { w: 54, h: 54 };
/** Margin between the room edges and the desks, in logical pixels. */
const MARGIN = { x: 8, top: WALL_H + 16, bottom: 8 };
/** Offset of the label below the top of a desk cell, in logical pixels. */
const LABEL_TOP = 37;
/** Duration of one animation frame, in milliseconds. */
const FRAME_MS = 320;
/** Size of one logical pixel in CSS pixels, by available width. */
const PIXEL_SIZE = [
  { minWidth: 1100, css: 4 },
  { minWidth: 700, css: 3 },
  { minWidth: 0, css: 2 },
];

/**
 * Draws the office on a canvas and keeps it in sync with the sessions.
 *
 * Observer of the session store (see main.js). Each session status is drawn
 * by its own renderer in `STATUS_RENDERERS` (Strategy pattern, selected by
 * status): adding a status means adding one entry.
 */
export class OfficeView {
  /**
   * @param {HTMLCanvasElement} canvas Canvas receiving the scene.
   * @param {HTMLElement} labels Container of the desk label buttons.
   * @param {HTMLElement} tooltip Element showing the hovered session.
   * @param {HTMLElement} emptyMessage Message shown when there is no session.
   */
  constructor(canvas, labels, tooltip, emptyMessage) {
    this.canvas = canvas;
    this.ctx = canvas.getContext("2d");
    this.labels = labels;
    this.tooltip = tooltip;
    this.emptyMessage = emptyMessage;
    /** @type {object[] | null} Sessions to draw; null until the first load. */
    this.sessions = null;
    /** @type {Array<{session: object, x: number, y: number, w: number, h: number}>} */
    this.desks = [];
    this.scale = 1;
    this.width = 200;
    this.height = 120;
    this.frame = 0;
    this.dirty = true;
    this.reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    /** @type {Map<string, HTMLButtonElement>} Label button of each session id, reused across updates. */
    this.labelButtons = new Map();
    /** @type {string | null} Id of the session whose tooltip is open. */
    this.tooltipId = null;

    new ResizeObserver(() => this.resize()).observe(canvas.parentElement);
    canvas.addEventListener("pointermove", (event) => this.showTooltipAt(event));
    canvas.addEventListener("pointerdown", (event) => this.showTooltipAt(event));
    canvas.addEventListener("pointerleave", () => this.hideTooltip());
    // One set of listeners for every label (event delegation): buttons are
    // created and reused freely without attaching anything to them.
    labels.addEventListener("pointerover", (event) => this.showTooltipForLabel(event.target));
    labels.addEventListener("pointerout", (event) => {
      // Moving between a label and its inner spans is not leaving it.
      const from = event.target instanceof Element ? event.target.closest(".desk-label") : null;
      const to = event.relatedTarget instanceof Element ? event.relatedTarget.closest(".desk-label") : null;
      if (from !== to) this.hideTooltip();
    });
    labels.addEventListener("click", (event) => this.showTooltipForLabel(event.target));
    labels.addEventListener("focusin", (event) => {
      event.target.setAttribute("aria-describedby", this.tooltip.id);
      this.showTooltipForLabel(event.target);
    });
    labels.addEventListener("focusout", (event) => {
      event.target.removeAttribute("aria-describedby");
      this.hideTooltip();
    });
    this.watchPixelRatio();
    this.resize();
    requestAnimationFrame((time) => this.tick(time));
  }

  /**
   * Replaces the sessions shown in the office (store observer).
   * @param {object[]} sessions Sessions sorted by id: desk positions stay stable.
   */
  update(sessions) {
    this.sessions = sessions;
    this.layout();
    this.canvas.setAttribute("aria-label", describe(sessions));
    this.emptyMessage.hidden = sessions.length > 0;
  }

  /**
   * Re-runs `resize()` when the device pixel ratio changes without any change
   * of width (window moved to another screen, browser zoom).
   */
  watchPixelRatio() {
    const query = window.matchMedia(`(resolution: ${window.devicePixelRatio || 1}dppx)`);
    query.addEventListener(
      "change",
      () => {
        this.resize();
        this.watchPixelRatio();
      },
      { once: true },
    );
  }

  /** Requests a redraw on the next animation frame. */
  invalidate() {
    this.dirty = true;
  }

  /** Recomputes the resolution from the available width. */
  resize() {
    const cssWidth = this.canvas.parentElement.clientWidth || 320;
    const ratio = window.devicePixelRatio || 1;
    const { css } = PIXEL_SIZE.find((size) => cssWidth >= size.minWidth);
    // Integer scale keeps every logical pixel a crisp square.
    this.scale = Math.max(1, Math.round(css * ratio));
    this.width = Math.floor(Math.round(cssWidth * ratio) / this.scale);
    this.layout();
  }

  /** Places one desk per session in a grid and sizes the canvas. */
  layout() {
    const count = this.sessions?.length ?? 0;
    const columns = Math.max(1, Math.floor((this.width - 2 * MARGIN.x) / CELL.w));
    const rows = Math.max(1, Math.ceil(count / columns));
    const used = Math.min(columns, Math.max(count, 1));
    const left = Math.floor((this.width - used * CELL.w) / 2);
    this.desks = (this.sessions ?? []).map((session, index) => ({
      session,
      x: left + (index % columns) * CELL.w,
      y: MARGIN.top + Math.floor(index / columns) * CELL.h,
      w: CELL.w,
      h: CELL.h,
    }));
    this.height = MARGIN.top + rows * CELL.h + MARGIN.bottom;

    // Resizing a canvas clears it: only do it when the size really changes.
    const deviceWidth = this.width * this.scale;
    const deviceHeight = this.height * this.scale;
    if (this.canvas.width !== deviceWidth || this.canvas.height !== deviceHeight) {
      const ratio = window.devicePixelRatio || 1;
      this.canvas.width = deviceWidth;
      this.canvas.height = deviceHeight;
      this.canvas.style.width = `${deviceWidth / ratio}px`;
      this.canvas.style.height = `${deviceHeight / ratio}px`;
    }
    this.placeLabels();
    this.refreshTooltip();
    this.invalidate();
  }

  /**
   * Updates the label buttons under the desks. Buttons are reused by session
   * id, so keyboard focus survives live updates; positions are percentages of
   * the canvas, so they follow any CSS size.
   */
  placeLabels() {
    const seen = new Set();
    this.desks.forEach((place, index) => {
      const { session } = place;
      seen.add(session.id);
      let button = this.labelButtons.get(session.id);
      if (!button) {
        button = document.createElement("button");
        button.type = "button";
        button.className = "desk-label";
        button.dataset.id = session.id;
        const name = document.createElement("span");
        name.className = "desk-label-name";
        // Status spelled out for screen readers; sighted users see the colour.
        const status = document.createElement("span");
        status.className = "visually-hidden";
        button.append(name, status);
        this.labelButtons.set(session.id, button);
      }
      const [name, status] = button.children;
      name.textContent = shortName(session.name);
      status.textContent = `, ${statusLabel(session.status)}`;
      button.dataset.status = session.status;
      button.style.left = `${((place.x + place.w / 2) / this.width) * 100}%`;
      button.style.top = `${((place.y + LABEL_TOP) / this.height) * 100}%`;
      button.style.maxWidth = `${((place.w - 2) / this.width) * 100}%`;
      // Keep DOM order equal to desk order, so Tab follows the grid.
      if (this.labels.children[index] !== button) {
        this.labels.insertBefore(button, this.labels.children[index] ?? null);
      }
    });
    this.labelButtons.forEach((button, id) => {
      if (!seen.has(id)) {
        button.remove();
        this.labelButtons.delete(id);
      }
    });
  }

  /**
   * Game loop: advances the animation frame and redraws when needed.
   * @param {DOMHighResTimeStamp} time
   */
  tick(time) {
    const frame = this.reducedMotion.matches ? 0 : Math.floor(time / FRAME_MS);
    // Skip drawing while the office is not visible (list view, hidden tab)
    // or when nothing changed since the last frame.
    const visible = !document.hidden && this.canvas.offsetParent !== null;
    if (visible && (frame !== this.frame || this.dirty)) {
      this.frame = frame;
      this.dirty = false;
      this.draw();
    }
    requestAnimationFrame((next) => this.tick(next));
  }

  /** Draws the whole scene. */
  draw() {
    const { ctx } = this;
    ctx.setTransform(this.scale, 0, 0, this.scale, 0, 0);
    ctx.imageSmoothingEnabled = false;
    this.drawRoom();
    this.desks.forEach((place) => this.drawDesk(place));
  }

  /** Draws the wall, windows, whiteboard, floor and decorations. */
  drawRoom() {
    const { ctx, width, height, frame } = this;
    // Floor: checkerboard of 16 px tiles.
    for (let y = WALL_H; y < height; y += 16) {
      for (let x = 0; x < width; x += 16) {
        ctx.fillStyle = ((x + y) / 16) % 2 === 0 ? COLORS.floorA : COLORS.floorB;
        ctx.fillRect(x, y, 16, 16);
      }
    }
    // Wall with a darker top band and a skirting line.
    ctx.fillStyle = COLORS.wall;
    ctx.fillRect(0, 0, width, WALL_H);
    ctx.fillStyle = COLORS.wallTop;
    ctx.fillRect(0, 0, width, 5);
    ctx.fillStyle = COLORS.wallTrim;
    ctx.fillRect(0, WALL_H - 3, width, 3);

    // Night windows, leaving room for the whiteboard on the right.
    const boardX = width - 74;
    for (let x = 16, i = 0; x + 30 < boardX - 4; x += 60, i += 1) {
      this.drawWindow(x, 9, i);
    }
    this.drawWhiteboard(boardX, 8);

    ctx.drawImage(plant(), 3, WALL_H - 8);
    ctx.drawImage(coffeeCorner(frame), width - 24, WALL_H - 14);
  }

  /**
   * Draws a window showing the night sky.
   * @param {number} x
   * @param {number} y
   * @param {number} index Window number, used to vary stars and moon.
   */
  drawWindow(x, y, index) {
    const { ctx } = this;
    ctx.fillStyle = COLORS.outline;
    ctx.fillRect(x, y, 30, 24);
    ctx.fillStyle = COLORS.sky;
    ctx.fillRect(x + 2, y + 2, 26, 20);
    ctx.fillStyle = COLORS.skyLight;
    ctx.fillRect(x + 2, y + 14, 26, 8);
    // Window bars.
    ctx.fillStyle = COLORS.outline;
    ctx.fillRect(x + 14, y + 2, 2, 20);
    ctx.fillRect(x + 2, y + 11, 26, 1);
    ctx.fillStyle = COLORS.star;
    const stars = [
      [5, 4],
      [20, 6],
      [9, 15],
      [24, 17],
      [18, 13],
    ];
    stars.forEach(([sx, sy], n) => {
      // One star twinkles per window.
      if (n !== (index + this.frame) % stars.length) ctx.fillRect(x + sx, y + sy, 1, 1);
    });
    if (index === 0) {
      ctx.fillStyle = COLORS.moon;
      ctx.fillRect(x + 20, y + 3, 4, 4);
      ctx.fillStyle = COLORS.sky;
      ctx.fillRect(x + 22, y + 3, 2, 2);
    }
  }

  /**
   * Draws the whiteboard: one bar per status, proportional to its count.
   * @param {number} x
   * @param {number} y
   */
  drawWhiteboard(x, y) {
    const { ctx } = this;
    ctx.fillStyle = COLORS.boardEdge;
    ctx.fillRect(x, y, 44, 28);
    ctx.fillStyle = COLORS.board;
    ctx.fillRect(x + 2, y + 2, 40, 24);
    const sessions = this.sessions ?? [];
    const max = Math.max(1, ...STATUS_ORDER.map((s) => count(sessions, s)));
    STATUS_ORDER.forEach((status, i) => {
      const h = Math.round((count(sessions, status) / max) * 18);
      ctx.fillStyle = STATUS_COLORS[status];
      ctx.fillRect(x + 5 + i * 7, y + 23 - h, 5, Math.max(h, 1));
    });
  }

  /**
   * Draws one desk with its character, screen and bubble.
   * @param {{session: object, x: number, y: number}} place
   */
  drawDesk({ session, x, y }) {
    const { ctx, frame } = this;
    const deskX = x + 12;
    const deskY = y + 22;
    const renderer = STATUS_RENDERERS[session.status] ?? STATUS_RENDERERS.completed;
    const scene = { ctx, frame, look: lookFor(session.id), deskX, deskY };

    // Shadow under the desk to anchor it on the floor.
    ctx.fillStyle = "rgba(18, 13, 26, 0.35)";
    ctx.fillRect(deskX - 2, deskY + 10, 34, 3);

    ctx.globalAlpha = renderer.dimmed ? 0.55 : 1;
    renderer.behind?.(scene);
    ctx.drawImage(desk(), deskX, deskY);
    ctx.drawImage(monitor(renderer.screen, frame % 4), deskX + 1, deskY - 9);
    renderer.front?.(scene);
    ctx.globalAlpha = 1;
    if (renderer.bubble) {
      // Bubbles bob up and down to catch the eye.
      const bob = renderer.bubbleBobs && frame % 2 === 1 ? -1 : 0;
      ctx.drawImage(bubble(renderer.bubble), deskX + 13, deskY - 24 + bob);
    }
  }

  /**
   * Shows the tooltip of the desk under the pointer, if any.
   * @param {PointerEvent} event
   */
  showTooltipAt(event) {
    const rect = this.canvas.getBoundingClientRect();
    const x = ((event.clientX - rect.left) / rect.width) * this.width;
    const y = ((event.clientY - rect.top) / rect.height) * this.height;
    const place = this.desks.find((d) => x >= d.x && x < d.x + d.w && y >= d.y && y < d.y + d.h);
    if (place) {
      this.showTooltipFor(place);
    } else {
      this.hideTooltip();
    }
  }

  /**
   * Shows the tooltip of the session whose label contains `target`.
   * @param {EventTarget} target
   */
  showTooltipForLabel(target) {
    const id = target instanceof Element ? target.closest(".desk-label")?.dataset.id : undefined;
    const place = id && this.desks.find((d) => d.session.id === id);
    if (place) this.showTooltipFor(place);
  }

  /**
   * Keeps an open tooltip in sync after an update: refreshed with the new
   * data and position, or hidden if its session is gone.
   */
  refreshTooltip() {
    if (this.tooltipId === null) return;
    const place = this.desks.find((d) => d.session.id === this.tooltipId);
    if (place) {
      this.showTooltipFor(place);
    } else {
      this.hideTooltip();
    }
  }

  /**
   * Shows the tooltip of a desk, above it.
   * @param {{session: object, x: number, y: number, w: number}} place
   */
  showTooltipFor(place) {
    const rect = this.canvas.getBoundingClientRect();
    const { session } = place;
    this.tooltipId = session.id;
    const [name, status, time] = this.tooltip.children;
    name.textContent = session.name;
    status.textContent = statusLabel(session.status);
    status.dataset.status = session.status;
    time.textContent = formatTime(session.updated_at);
    this.tooltip.hidden = false;
    // Position the tooltip above the desk, kept inside the office frame.
    const half = this.tooltip.offsetWidth / 2;
    const center = ((place.x + place.w / 2) / this.width) * rect.width;
    const cssX = Math.min(Math.max(center, half), rect.width - half);
    // Above the speech bubble, which starts at the top of the cell.
    const cssY = ((place.y - 3) / this.height) * rect.height;
    this.tooltip.style.left = `${cssX}px`;
    this.tooltip.style.top = `${cssY}px`;
  }

  /** Hides the tooltip. */
  hideTooltip() {
    this.tooltipId = null;
    this.tooltip.hidden = true;
  }
}

/**
 * How each status is drawn: one renderer per status (Strategy pattern).
 *
 * - `screen`: monitor state; `bubble`: bubble kind or null;
 * - `behind`: drawn before the desk (the character); `front`: after it;
 * - `dimmed`: draw the desk half transparent.
 */
const STATUS_RENDERERS = {
  starting: {
    screen: "starting",
    bubble: "starting",
    behind: (s) => drawCharacter(s, "sit", s.frame % 6 === 5 ? 1 : 0),
  },
  running: {
    screen: "running",
    bubble: null,
    behind: (s) => drawCharacter(s, "sit", s.frame % 8 === 7 ? 1 : 0),
    front: (s) => drawTypingHands(s),
  },
  waiting: {
    screen: "waiting",
    bubble: "waiting",
    bubbleBobs: true,
    behind: (s) => drawCharacter(s, "up", s.frame % 2),
  },
  failed: {
    screen: "failed",
    bubble: "failed",
    behind: (s) => drawCharacter(s, "slump", 0),
  },
  completed: {
    // The agent went home: empty chair, screen off.
    screen: "completed",
    bubble: "completed",
    dimmed: true,
    behind: (s) => drawEmptyChair(s),
  },
};

/**
 * Draws the character of a desk.
 * @param {{ctx: CanvasRenderingContext2D, look: object, deskX: number, deskY: number}} scene
 * @param {"sit" | "up" | "slump"} pose
 * @param {number} frame
 */
function drawCharacter({ ctx, look, deskX, deskY }, pose, frame) {
  ctx.drawImage(character(look, pose, frame), deskX + 14, deskY - 10);
}

/**
 * Draws two hands moving on the desk, as if typing.
 * @param {{ctx: CanvasRenderingContext2D, look: object, frame: number, deskX: number, deskY: number}} scene
 */
function drawTypingHands({ ctx, look, frame, deskX, deskY }) {
  ctx.fillStyle = look.skin;
  ctx.fillRect(deskX + 16, deskY + (frame % 2), 2, 1);
  ctx.fillRect(deskX + 22, deskY + ((frame + 1) % 2), 2, 1);
}

/**
 * Draws the back of an empty chair behind the desk.
 * @param {{ctx: CanvasRenderingContext2D, deskX: number, deskY: number}} scene
 */
function drawEmptyChair({ ctx, deskX, deskY }) {
  ctx.fillStyle = COLORS.outline;
  ctx.fillRect(deskX + 15, deskY - 7, 10, 7);
  ctx.fillStyle = "#4a4f66";
  ctx.fillRect(deskX + 16, deskY - 6, 8, 6);
}

/**
 * Counts the sessions having `status`.
 * @param {object[]} sessions
 * @param {string} status
 * @returns {number}
 */
function count(sessions, status) {
  return sessions.filter((session) => session.status === status).length;
}

/**
 * Text alternative of the canvas for screen readers.
 * @param {object[]} sessions
 * @returns {string}
 */
function describe(sessions) {
  if (sessions.length === 0) return "Bureau vide : aucune session.";
  const parts = STATUS_ORDER.map((status) => [status, count(sessions, status)])
    .filter(([, n]) => n > 0)
    .map(([status, n]) => `${n} ${statusLabel(status).toLowerCase()}`);
  return `Bureau : ${sessions.length} session(s), ${parts.join(", ")}.`;
}
