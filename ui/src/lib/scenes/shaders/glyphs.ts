/**
 * Tiny 3x5 pixel font for scenes that show characters: digits first, then letters and signs.
 * Every number holds 15 bits, the top left pixel is the highest one.
 */
export const GLYPHS = `
const int FONT[32] = int[32](
  31599, 11415, 29671, 29647, 23497, 31183, 31215, 29330, 31727, 31695,
  31725, 27566, 31015, 27502, 31207, 31204, 1488, 448, 3640, 9362,
  17492, 5265, 21845, 24403, 23421, 23213, 23186, 29351, 15083, 31597, 8338, 22861
);
// Coverage of one character. f runs from 0 to 1 inside its cell.
float glyph(int id, vec2 f) {
  vec2 g = (f - vec2(0.16, 0.12)) / vec2(0.68, 0.76) * vec2(3.0, 5.0);
  if (g.x < 0.0 || g.y < 0.0 || g.x >= 3.0 || g.y >= 5.0) return 0.0;
  ivec2 c = ivec2(g);
  int bit = c.y * 3 + (2 - c.x);
  return float((FONT[id & 31] >> bit) & 1);
}
`;
