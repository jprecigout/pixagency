/**
 * Pixel-art sprites of the office, drawn pixel by pixel on canvases.
 *
 * Every sprite is rendered once into an offscreen canvas and cached: the
 * office then only copies bitmaps. This is the Flyweight pattern: all desks
 * share the same desk sprite, all characters with the same look and pose
 * share one bitmap.
 * @module sprites
 */

/** Colours of the scene, one place to restyle the office. */
export const COLORS = {
  outline: "#1a1424",
  wallTop: "#2b2f5c",
  wall: "#353a6e",
  wallTrim: "#262a52",
  sky: "#16204a",
  skyLight: "#22306a",
  star: "#e8e6ff",
  moon: "#f4e9b8",
  floorA: "#3b2f55",
  floorB: "#43365f",
  woodLight: "#d8935a",
  wood: "#b86f3c",
  woodDark: "#8a4c26",
  monitor: "#2a2d3c",
  monitorEdge: "#454a60",
  bubble: "#f7f4ea",
  plantPot: "#c0603d",
  plantLeaf: "#3fa35a",
  plantLeafDark: "#2c7a41",
  board: "#ecebe4",
  boardEdge: "#9b9aa8",
  machine: "#5b6378",
  coffee: "#6b3f22",
};

/** One colour per session status, shared with the CSS (see style.css). */
export const STATUS_COLORS = {
  starting: "#7aa2ff",
  running: "#4cd98a",
  waiting: "#ffc94d",
  completed: "#8a8fa3",
  failed: "#ff6b6b",
};

/** Hair colours a character can get. */
const HAIR = ["#3a2618", "#e2b84c", "#b8452f", "#8b5cc7", "#2f6fb8", "#e8e2d8", "#d86fa0"];
/** Shirt colours a character can get. */
const SHIRTS = ["#e8743b", "#3f8fd8", "#5bbf6a", "#c55bd0", "#e0c040", "#5f6d8c", "#d84d5e"];
/** Skin tones a character can get. */
const SKINS = ["#f2c9a0", "#d9a27a", "#a86f4c", "#6e4630"];

/** Width and height of a character sprite, in pixels. */
export const CHARACTER_SIZE = { w: 12, h: 12 };
/** Width and height of a desk sprite, in pixels. */
export const DESK_SIZE = { w: 30, h: 12 };
/** Width and height of a monitor sprite, in pixels. */
export const MONITOR_SIZE = { w: 12, h: 10 };
/** Width and height of a speech bubble sprite, in pixels. */
export const BUBBLE_SIZE = { w: 13, h: 11 };

/** Flyweight cache: one offscreen canvas per sprite key. */
const cache = new Map();

/**
 * Returns the cached sprite for `key`, drawing it on first use.
 * @param {string} key Unique description of the sprite.
 * @param {number} w Width in pixels.
 * @param {number} h Height in pixels.
 * @param {(px: (x: number, y: number, w: number, h: number, color: string) => void) => void} paint
 * @returns {HTMLCanvasElement}
 */
function sprite(key, w, h, paint) {
  let canvas = cache.get(key);
  if (!canvas) {
    canvas = document.createElement("canvas");
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext("2d");
    paint((x, y, rw, rh, color) => {
      ctx.fillStyle = color;
      ctx.fillRect(x, y, rw, rh);
    });
    cache.set(key, canvas);
  }
  return canvas;
}

/**
 * Small, stable hash of a string (FNV-1a), used to give each session the
 * same look on every page load.
 * @param {string} text
 * @returns {number} Unsigned 32-bit hash.
 */
export function hash(text) {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i += 1) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}

/**
 * Picks the hair, skin and shirt colours of a session's character.
 * @param {string} sessionId
 * @returns {{hair: string, skin: string, shirt: string}}
 */
export function lookFor(sessionId) {
  const h = hash(sessionId);
  return {
    hair: HAIR[h % HAIR.length],
    skin: SKINS[(h >>> 8) % SKINS.length],
    shirt: SHIRTS[(h >>> 16) % SHIRTS.length],
  };
}

/**
 * Darkens a `#rrggbb` colour, for shading.
 * @param {string} color
 * @param {number} amount Factor between 0 (black) and 1 (unchanged).
 * @returns {string}
 */
function shade(color, amount) {
  const value = parseInt(color.slice(1), 16);
  const channel = (shift) => Math.round(((value >> shift) & 0xff) * amount);
  return `rgb(${channel(16)}, ${channel(8)}, ${channel(0)})`;
}

/**
 * Character seen from the front, sitting behind a desk (waist up).
 *
 * Poses: `sit` (eyes open or blinking), `up` (both arms raised, waving),
 * `slump` (head down after a failure).
 * @param {{hair: string, skin: string, shirt: string}} look
 * @param {"sit" | "up" | "slump"} pose
 * @param {number} frame Animation frame (0 or 1).
 * @returns {HTMLCanvasElement}
 */
export function character(look, pose, frame) {
  const key = `char:${look.hair}:${look.skin}:${look.shirt}:${pose}:${frame}`;
  return sprite(key, CHARACTER_SIZE.w, CHARACTER_SIZE.h, (px) => {
    const shirtDark = shade(look.shirt, 0.75);
    const skinDark = shade(look.skin, 0.8);
    // A slumped character has the head lowered by two pixels.
    const dy = pose === "slump" ? 2 : 0;

    // Torso and shoulders (the desk hides everything below).
    px(2, 8, 8, 4, look.shirt);
    px(1, 9, 10, 3, look.shirt);
    px(5, 8, 2, 1, shirtDark);

    // Neck, face and hair.
    px(4, 7 + Math.min(dy, 1), 4, 1, skinDark);
    px(2, 3 + dy, 8, 4, look.skin);
    px(2, 0 + dy, 8, 1, look.hair);
    px(1, 1 + dy, 10, 2, look.hair);
    px(1, 3 + dy, 1, 2, look.hair);
    px(10, 3 + dy, 1, 2, look.hair);

    // Eyes: open, blinking (sit, frame 1) or closed (slump).
    const eyesClosed = pose === "slump" || (pose === "sit" && frame === 1);
    if (eyesClosed) {
      px(3, 5 + dy, 2, 1, COLORS.outline);
      px(7, 5 + dy, 2, 1, COLORS.outline);
    } else {
      px(4, 4 + dy, 1, 2, COLORS.outline);
      px(7, 4 + dy, 1, 2, COLORS.outline);
    }
    // Mouth: open when cheering for attention, small otherwise.
    if (pose === "up") {
      px(5, 6, 2, 1, COLORS.outline);
    } else if (pose === "sit") {
      px(5, 6, 2, 1, skinDark);
    }

    if (pose === "up") {
      // Raised arms; hands go one pixel higher on frame 1 (waving).
      const lift = frame === 1 ? 1 : 0;
      px(0, 4 - lift, 1, 6 + lift, look.shirt);
      px(11, 4 - lift, 1, 6 + lift, look.shirt);
      px(0, 2 - lift, 1, 2, look.skin);
      px(11, 2 - lift, 1, 2, look.skin);
    }
  });
}

/**
 * Wooden desk seen from the front.
 * @returns {HTMLCanvasElement}
 */
export function desk() {
  return sprite("desk", DESK_SIZE.w, DESK_SIZE.h, (px) => {
    px(0, 0, 30, 3, COLORS.woodLight);
    px(0, 3, 30, 1, COLORS.woodDark);
    px(1, 4, 28, 6, COLORS.wood);
    px(18, 5, 10, 4, COLORS.woodDark);
    px(19, 6, 8, 2, COLORS.wood);
    px(22, 6, 2, 1, COLORS.woodLight);
    px(1, 10, 2, 2, COLORS.woodDark);
    px(27, 10, 2, 2, COLORS.woodDark);
  });
}

/**
 * Computer monitor whose screen reflects the session status.
 * @param {string} status Session status.
 * @param {number} frame Animation frame (0 to 3).
 * @returns {HTMLCanvasElement}
 */
export function monitor(status, frame) {
  return sprite(`monitor:${status}:${frame}`, MONITOR_SIZE.w, MONITOR_SIZE.h, (px) => {
    px(0, 0, 12, 8, COLORS.monitorEdge);
    px(1, 1, 10, 6, COLORS.monitor);
    px(5, 8, 2, 1, COLORS.monitorEdge);
    px(3, 9, 6, 1, COLORS.monitorEdge);
    switch (status) {
      case "running": {
        // Lines of "code" scrolling up, one row per frame.
        const widths = [6, 4, 7, 3, 5, 8];
        for (let row = 0; row < 3; row += 1) {
          const w = widths[(row + frame) % widths.length];
          px(2, 2 + row * 2, w, 1, row === 2 ? STATUS_COLORS.running : "#7fb0ff");
        }
        break;
      }
      case "waiting":
        // Blinking prompt cursor.
        px(2, 5, 2, 1, STATUS_COLORS.waiting);
        if (frame % 2 === 0) px(5, 4, 1, 2, STATUS_COLORS.waiting);
        break;
      case "starting":
        // Loading bar filling up.
        px(2, 4, 8, 1, COLORS.monitorEdge);
        px(2, 4, 2 + frame * 2, 1, STATUS_COLORS.starting);
        break;
      case "failed":
        px(1, 1, 10, 6, "#5a1f2a");
        px(5, 2, 2, 2, STATUS_COLORS.failed);
        px(5, 5, 2, 1, STATUS_COLORS.failed);
        break;
      default:
        // Completed: screen off.
        break;
    }
  });
}

/** 7x5 glyphs drawn inside the speech bubbles ('#' = pixel). */
const GLYPHS = {
  waiting: ["...#...", "...#...", "...#...", ".......", "...#..."],
  starting: [".......", ".......", "#.#.#..", ".......", "......."],
  completed: ["......#", ".....#.", "#...#..", ".#.#...", "..#...."],
  failed: ["#.....#", ".#...#.", "..#.#..", ".#...#.", "#.....#"],
};

/**
 * Speech bubble shown above a character.
 * @param {"waiting" | "starting" | "completed" | "failed"} kind
 * @returns {HTMLCanvasElement}
 */
export function bubble(kind) {
  return sprite(`bubble:${kind}`, BUBBLE_SIZE.w, BUBBLE_SIZE.h, (px) => {
    px(1, 0, 11, 1, COLORS.outline);
    px(1, 8, 11, 1, COLORS.outline);
    px(0, 1, 1, 7, COLORS.outline);
    px(12, 1, 1, 7, COLORS.outline);
    px(1, 1, 11, 7, COLORS.bubble);
    // Tail pointing to the character.
    px(5, 9, 2, 1, COLORS.outline);
    px(6, 10, 1, 1, COLORS.outline);
    px(5, 8, 2, 1, COLORS.bubble);
    const color = STATUS_COLORS[kind];
    GLYPHS[kind].forEach((line, y) => {
      [...line].forEach((cell, x) => {
        if (cell === "#") px(3 + x, 2 + y, 1, 1, kind === "starting" ? COLORS.outline : color);
      });
    });
  });
}

/**
 * Potted plant (decoration).
 * @returns {HTMLCanvasElement}
 */
export function plant() {
  return sprite("plant", 10, 14, (px) => {
    px(3, 0, 2, 3, COLORS.plantLeaf);
    px(1, 2, 3, 3, COLORS.plantLeafDark);
    px(5, 1, 3, 4, COLORS.plantLeaf);
    px(2, 4, 6, 3, COLORS.plantLeaf);
    px(4, 3, 1, 4, COLORS.plantLeafDark);
    px(2, 8, 6, 1, COLORS.woodDark);
    px(2, 9, 6, 5, COLORS.plantPot);
    px(3, 13, 4, 1, COLORS.woodDark);
  });
}

/**
 * Coffee machine on a small cabinet (decoration).
 * @param {number} frame Animation frame, used for the steam.
 * @returns {HTMLCanvasElement}
 */
export function coffeeCorner(frame) {
  return sprite(`coffee:${frame % 2}`, 20, 24, (px) => {
    // Steam puff alternating left and right.
    px(frame % 2 === 0 ? 7 : 8, 0, 1, 2, "#c9c6d8");
    px(3, 3, 10, 10, COLORS.machine);
    px(4, 4, 8, 3, "#3c4254");
    px(5, 5, 2, 1, STATUS_COLORS.running);
    px(6, 9, 4, 3, "#3c4254");
    px(7, 10, 2, 2, COLORS.coffee);
    px(0, 13, 20, 2, COLORS.woodLight);
    px(1, 15, 18, 9, COLORS.wood);
    px(9, 16, 2, 7, COLORS.woodDark);
  });
}
