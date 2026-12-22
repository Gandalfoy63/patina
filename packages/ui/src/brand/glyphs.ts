// The logo's letters extended to a small alphabet, for words set in the
// logo's own hand (<BrandText />, <DepotLogo />). Same construction as
// "atina" in geometry.ts: stems 20 wide, bowls drawn with arcs of radius 36,
// ascenders cut at 45 degrees like the cartridge's corner. Horizontal strokes
// drop to 18, or less where three of them share the x-height.

/** Lines every glyph sits on, in glyph units (y down). */
export const ASCENDER = 76;
export const X_HEIGHT_TOP = 104;
export const BASELINE = 176;
export const DESCENDER = 204;
export const X_HEIGHT = BASELINE - X_HEIGHT_TOP;

/** Space between two letters, the average of the gaps in "atina". */
export const GLYPH_GAP = 14;

export type Glyph = {
  /** Path in glyph units, starting at x 0. Fill with the even-odd rule. */
  d: string;
  /** Width before the next gap. Off from the ink where the spacing needs a nudge. */
  advance: number;
};

const SPACE: Glyph = { d: "", advance: 22 };

export const GLYPHS: Readonly<Record<string, Glyph>> = {
  " ": SPACE,
  a: {
    d: "M60 104 V176 H36 A36 36 0 0 1 36 104 Z M40 124 V156 H36 A16 16 0 0 1 36 124 Z",
    advance: 60,
  },
  b: {
    d: "M0 76 H14 L20 82 V104 H24 A36 36 0 0 1 24 176 H0 Z M20 124 V156 H24 A16 16 0 0 0 24 124 Z",
    advance: 60,
  },
  c: {
    d: "M36 104 H50 L56 110 V124 H36 A16 16 0 0 0 36 156 H56 V176 H36 A36 36 0 0 1 36 104 Z",
    advance: 54,
  },
  d: {
    d: "M40 76 H54 L60 82 V176 H36 A36 36 0 0 1 36 104 H40 Z M40 124 V156 H36 A16 16 0 0 1 36 124 Z",
    advance: 60,
  },
  e: {
    d: "M36 104 A36 36 0 0 1 72 140 V148 H22.1 A16 16 0 0 0 36 156 H64 V176 H36 A36 36 0 0 1 36 104 Z M21.2 134 A16 16 0 0 1 50.8 134 Z",
    advance: 70,
  },
  f: {
    d: "M36 76 H42 L48 82 V94 H38 A8 8 0 0 0 30 102 V104 H48 V122 H30 V176 H10 V122 H0 V104 H10 V102 A26 26 0 0 1 36 76 Z",
    advance: 42,
  },
  g: {
    d: "M60 104 V178 A26 26 0 0 1 34 204 H8 V186 H32 A8 8 0 0 0 40 178 V176 H36 A36 36 0 0 1 36 104 Z M40 124 V156 H36 A16 16 0 0 1 36 124 Z",
    advance: 60,
  },
  h: {
    d: "M0 76 H14 L20 82 V104 H28 A32 32 0 0 1 60 136 V176 H40 V136 A12 12 0 0 0 28 124 H20 V176 H0 Z",
    advance: 60,
  },
  i: { d: "M0 104 H20 V176 H0 Z M0 76 H14 L20 82 V94 H0 Z", advance: 22 },
  j: {
    d: "M14 104 H34 V178 A26 26 0 0 1 8 204 H0 V186 H6 A8 8 0 0 0 14 178 Z M14 76 H28 L34 82 V94 H14 Z",
    advance: 35,
  },
  k: {
    d: "M0 76 H14 L20 82 V126 L42 104 H69 L45 128 L71 176 H48 L31 143 L20 154 V176 H0 Z",
    advance: 66,
  },
  l: { d: "M0 76 H14 L20 82 V176 H0 Z", advance: 22 },
  m: {
    d: "M0 104 H68 A32 32 0 0 1 100 136 V176 H80 V136 A12 12 0 0 0 68 124 H60 V176 H40 V136 A12 12 0 0 0 28 124 H20 V176 H0 Z",
    advance: 101,
  },
  n: {
    d: "M0 104 H28 A32 32 0 0 1 60 136 V176 H40 V136 A12 12 0 0 0 28 124 H20 V176 H0 Z",
    advance: 60,
  },
  o: {
    d: "M36 104 A36 36 0 0 1 36 176 A36 36 0 0 1 36 104 Z M36 124 A16 16 0 0 0 36 156 A16 16 0 0 0 36 124 Z",
    advance: 70,
  },
  p: {
    d: "M0 104 H24 A36 36 0 0 1 24 176 H20 V198 L14 204 H0 Z M20 124 V156 H24 A16 16 0 0 0 24 124 Z",
    advance: 60,
  },
  q: {
    d: "M60 104 V198 L54 204 H40 V176 H36 A36 36 0 0 1 36 104 Z M40 124 V156 H36 A16 16 0 0 1 36 124 Z",
    advance: 60,
  },
  r: {
    d: "M0 104 H38 L44 110 V124 H32 A12 12 0 0 0 20 136 V176 H0 Z",
    advance: 38,
  },
  s: {
    d: "M22.5 104 H48 L54 110 V122 H22.5 A4.5 4.5 0 0 0 22.5 131 H33.5 A22.5 22.5 0 0 1 33.5 176 H2 V158 H33.5 A4.5 4.5 0 0 0 33.5 149 H22.5 A22.5 22.5 0 0 1 22.5 104 Z",
    advance: 55,
  },
  t: { d: "M0 96 L20 76 V104 H40 V122 H20 V176 H0 Z", advance: 36 },
  u: {
    d: "M0 104 H20 V144 A12 12 0 0 0 32 156 H40 V104 H60 V176 H32 A32 32 0 0 1 0 144 Z",
    advance: 60,
  },
  v: { d: "M0 104 H22 L36 145 L50 104 H72 L47 176 H25 Z", advance: 66 },
  w: {
    d: "M0 104 H21 L32 146 L43 104 H63 L74 146 L85 104 H106 L85 176 H64 L53 137 L42 176 H21 Z",
    advance: 100,
  },
  x: {
    d: "M0 104 H25 L36 121 L47 104 H72 L48.5 140 L72 176 H47 L36 159 L25 176 H0 L23.5 140 Z",
    advance: 66,
  },
  y: {
    d: "M0 104 H20 V144 A12 12 0 0 0 32 156 H40 V104 H60 V178 A26 26 0 0 1 34 204 H8 V186 H32 A8 8 0 0 0 40 178 V176 H32 A32 32 0 0 1 0 144 Z",
    advance: 60,
  },
  z: { d: "M0 104 H58 V122 L28 158 H58 V176 H0 V158 L30 122 H0 Z", advance: 57 },
  "0": {
    d: "M0 108 A32 32 0 0 1 64 108 V144 A32 32 0 0 1 0 144 Z M20 108 V144 A12 12 0 0 0 44 144 V108 A12 12 0 0 0 20 108 Z",
    advance: 64,
  },
  "1": { d: "M0 96 L20 76 H38 V176 H18 V106 H0 Z", advance: 40 },
  "2": {
    d: "M4 76 H30 A30 30 0 0 1 51.2 127.2 L20.4 158 H60 V176 H0 V153 L38.5 114.5 A12 12 0 0 0 30 94 H4 Z",
    advance: 60,
  },
  "3": {
    d: "M2 76 H30 A29.5 29.5 0 0 1 51.2 126 A29.5 29.5 0 0 1 30 176 H2 V158 H30 A11.5 11.5 0 0 0 30 135 H12 V117 H30 A11.5 11.5 0 0 0 30 94 H2 Z",
    advance: 59,
  },
  "4": {
    d: "M30 76 H58 V138 H70 V156 H58 V176 H38 V156 H0 V140 Z M38 100 L20 138 H38 Z",
    advance: 68,
  },
  "5": {
    d: "M2 76 H56 V94 H22 V112 H30 A32 32 0 0 1 30 176 H2 V158 H30 A14 14 0 0 0 30 130 H2 Z",
    advance: 62,
  },
  "6": {
    d: "M36 76 H56 V94 H38 A18 18 0 0 0 20 112 H32 A32 32 0 1 1 0 144 V112 A36 36 0 0 1 36 76 Z M32 131 A13 13 0 0 0 32 157 A13 13 0 0 0 32 131 Z",
    advance: 64,
  },
  "7": { d: "M0 76 H60 V94 L32 176 H10 L38 94 H0 Z", advance: 58 },
  "8": {
    d: "M32 76 A27 27 0 0 1 51.9 121.2 A31 31 0 1 1 12.1 121.2 A27 27 0 0 1 32 76 Z M32 93 A10 10 0 0 0 32 113 A10 10 0 0 0 32 93 Z M32 132 A13 13 0 0 0 32 158 A13 13 0 0 0 32 132 Z",
    advance: 63,
  },
  "9": {
    d: "M28 176 H8 V158 H26 A18 18 0 0 0 44 140 H32 A32 32 0 1 1 64 108 V140 A36 36 0 0 1 28 176 Z M32 121 A13 13 0 0 0 32 95 A13 13 0 0 0 32 121 Z",
    advance: 64,
  },
  "'": { d: "M0 76 H20 V96 L4 112 V96 H0 Z", advance: 20 },
  ".": { d: "M0 156 H14 L20 162 V176 H0 Z", advance: 20 },
  ",": { d: "M0 156 H20 V180 L4 196 V176 H0 Z", advance: 20 },
  ":": {
    d: "M0 104 H14 L20 110 V124 H0 Z M0 156 H14 L20 162 V176 H0 Z",
    advance: 20,
  },
};

const DESCENDING = new Set(["g", "j", "p", "q", "y", ","]);
/** The combining accents that NFD splits off their letter. */
const ACCENTS = /\p{M}/gu;

export type PlacedGlyph = {
  d: string;
  /** Left edge in glyph units. */
  x: number;
  /** Goes below the baseline, so it needs the lower clip. */
  isDescending: boolean;
};

/**
 * Sets a line of text. Accents are dropped and characters without a glyph
 * become spaces; the caller labels the drawing with the real text. Spaces
 * take width but give no glyph.
 */
export function layoutText(text: string): { glyphs: PlacedGlyph[]; width: number } {
  const glyphs: PlacedGlyph[] = [];
  let x = 0;
  const letters = text
    .toLowerCase()
    .normalize("NFD")
    .replace(ACCENTS, "")
    .replaceAll("\u2019", "'");
  for (const letter of letters) {
    const glyph = GLYPHS[letter] ?? SPACE;
    if (glyph.d) glyphs.push({ d: glyph.d, x, isDescending: DESCENDING.has(letter) });
    x += glyph.advance + GLYPH_GAP;
  }
  return { glyphs, width: Math.max(0, x - GLYPH_GAP) };
}
