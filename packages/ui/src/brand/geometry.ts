// The Patina logo, drawn once: the launcher, the Depot admin, the mobile app
// and the website all build it from these shapes. A 256 by 256 grid.

/** The cartridge: 45-degree chamfer top right, narrower connector below. */
export const CARTRIDGE = "M56 24 H168 L200 56 V200 H184 V232 H72 V200 H56 Z";

/** The P cut through the cartridge, its counter kept solid (even-odd). */
export const LETTER_P =
  "M86 64 H134 A36 36 0 0 1 134 136 H114 V176 H86 Z M114 92 H134 A8 8 0 0 1 134 108 H114 Z";

/** A block behind the P, well inside the cartridge so it never shows at the edge. */
export const CARTRIDGE_INSIDE = "M74 52 H182 V188 H74 Z";

/**
 * The rest of the name, drawn in the P's style: the cartridge's P is the
 * first letter. Baseline 176, x-height 104, stroke 20.
 */
export const LETTERS = [
  /* a */ "M60 104 V176 H36 A36 36 0 0 1 36 104 Z M40 124 V156 H36 A16 16 0 0 1 36 124 Z",
  /* t */ "M72 96 L92 76 V104 H112 V122 H92 V176 H72 Z",
  /* i */ "M122 104 H142 V176 H122 Z M122 76 H136 L142 82 V94 H122 Z",
  /* n */ "M158 104 H186 A32 32 0 0 1 218 136 V176 H198 V136 A12 12 0 0 0 186 124 H178 V176 H158 Z",
  /* a */ "M292 104 V176 H268 A36 36 0 0 1 268 104 Z M272 124 V156 H268 A16 16 0 0 1 268 124 Z",
] as const;

/** The letters take the cartridge P's cap height and baseline, one letter gap after it. */
export const WORD_TRANSFORM = "translate(214 -21.12) scale(1.12)";

/** Where the letters rise from: everything above the baseline. */
export const WORD_CLIP = { x: 200, y: 0, width: 360, height: 176 };

/** The speed streaks behind the P as it flies in. */
export const STREAKS = [
  { x: -10, y: 70, width: 84, opacity: 1 },
  { x: -40, y: 104, width: 114, opacity: 0.7 },
  { x: 6, y: 150, width: 68, opacity: 0.5 },
] as const;
export const STREAK_HEIGHT = 8;

/** The mark alone keeps its square grid; the full logo is cropped to its ink. */
export const MARK_VIEWBOX = "0 0 256 256";
export const FULL_VIEWBOX = { x: 56, y: 24, width: 485, height: 208 };
