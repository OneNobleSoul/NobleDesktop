import type { SceneSource } from '../types';
import { GLYPHS } from './glyphs';

export const blueprint: SceneSource = {
  name: { de: 'Bauplan', en: 'Blueprint' },
  tags: ['tech'],
  glsl: `${GLYPHS}
// Distance to the outline of a gear, negative inside. n teeth, angle in turns of a tooth.
float gear(vec2 q, float r, float n, float turn) {
  float a = atan(q.y, q.x) / TAU * n + turn;
  float tooth = abs(fract(a) - 0.5) * 2.0;
  float d = length(q);
  float flank = sat((tooth - 0.36) / 0.28);
  // On the flanks the outline is steep, dividing by its length gives a true distance.
  float steep = abs(flank - 0.5) < 0.5 ? 0.0261 * n / max(d, 0.05) : 0.0;
  return (d - r - mix(-0.011, 0.012, flank)) / sqrt(1.0 + steep * steep);
}

// Pen strokes of one gear with hub and spokes.
float drawGear(vec2 q, float r, float n, float turn, float spokes) {
  float d = length(q);
  float ink = line(gear(q, r, n, turn), 0.0011);
  ink = max(ink, line(d - r * 0.17, 0.0011));
  ink = max(ink, line(d - r * 0.27, 0.0007));
  ink = max(ink, line(d - r + 0.03, 0.0007));
  float a = atan(q.y, q.x) / TAU + turn / n;
  float s = (fract(a * spokes) - 0.5) / spokes * TAU * d;
  float window = max(max(d - r + 0.042, r * 0.36 - d), 0.012 + r * 0.05 - abs(s));
  ink = max(ink, line(window, 0.0008));
  // Hatching marks the cut hub.
  float hatch = line(fract((q.x + q.y) * 95.0) / 95.0 - 0.005, 0.0004) * step(d, r * 0.27) * step(r * 0.17, d);
  // Pitch circle and centre lines.
  float dash = step(fract(a * n * 0.5 - turn / 2.0), 0.6);
  ink = max(ink, max(line(d - r, 0.0005) * dash * 0.6, hatch * 0.6));
  vec2 c = abs(q);
  float axis = min(c.x + step(r + 0.045, c.y), c.y + step(r + 0.045, c.x));
  float along = c.x < c.y ? q.y : q.x;
  float mark = fract(along * 26.0);
  return max(ink, line(axis, 0.0005) * (step(mark, 0.62) + step(0.76, mark) * step(mark, 0.86)) * 0.75);
}

float number(vec2 q, float value) {
  q /= vec2(0.0135, 0.02);
  float ink = 0.0;
  if (q.y < 0.0 || q.y > 1.0 || q.x < 0.0 || q.x > 3.0) return 0.0;
  float place = 2.0 - floor(q.x);
  int digit = int(mod(floor(value / pow(10.0, place) + 0.001), 10.0));
  return glyph(digit, vec2(fract(q.x), q.y));
}

// Dimension line between two points on the same height, with ticks and a number.
float dimension(vec2 q, float a, float b, float value) {
  float ink = line(q.y, 0.0005) * step(a, q.x) * step(q.x, b);
  float mid = (a + b) * 0.5;
  ink *= step(0.03, abs(q.x - mid));
  float side = min(abs(q.x - a), abs(q.x - b));
  ink = max(ink, line(side, 0.0005) * step(abs(q.y - 0.004), 0.014));
  float tick = q.x - (q.x < mid ? a : b);
  ink = max(ink, line(tick - q.y, 0.0009) * step(abs(q.y), 0.006));
  return max(ink, number(q - vec2(mid - 0.02, -0.01), value));
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec3 tint = mix(blend(cBg, cAccent, 0.1), blend(blend(cSurface, cMuted, 0.1), cAccent, 0.05), uDark);
  vec3 paper = blend(tint, cBg, 0.6 * smoothstep(0.2, 1.1, length(p - vec2(0.3, 0.1))));
  vec3 col = paper * (0.97 + 0.06 * fbm2(p * 60.0));
  vec3 ink = mix(blend(cAccent, cDeep, 0.35), blend(cGlow, cText, 0.4), uDark);
  vec3 red = cAccent2;
  vec2 q = p + parallax(0.25);
  vec2 small = abs(fract(q * 32.0 + 0.5) - 0.5) / 32.0, large = abs(fract(q * 6.4 + 0.5) - 0.5) / 6.4;
  col = blend(col, ink, 0.075 * max(line(small.x, 0.0004), line(small.y, 0.0004)));
  col = blend(col, ink, 0.17 * max(line(large.x, 0.0005), line(large.y, 0.0005)));

  // Gear train. Radii follow the number of teeth, so the wheels really mesh.
  vec2 g = p + parallax(0.6);
  float u = t * 0.09;
  vec2 a = at(0.57, 0.53);
  const float R1 = 0.24, R2 = 0.12, R3 = 0.16667;
  vec2 b = a + (R1 + R2) * vec2(cos(0.72), sin(0.72));
  vec2 c = b + (R2 + R3) * vec2(cos(-0.95), sin(-0.95));
  float t2 = -u + 0.5 - (0.72 / TAU * 36.0 + (0.72 + PI) / TAU * 18.0);
  float t3 = u - 0.5 - ((-0.95) / TAU * 18.0 + t2) - (-0.95 + PI) / TAU * 25.0;
  float pen = drawGear(g - a, R1, 36.0, u, 5.0);
  pen = max(pen, drawGear(g - b, R2, 18.0, t2, 3.0));
  pen = max(pen, drawGear(g - c, R3, 25.0, t3, 4.0));
  float solid = min(gear(g - a, R1, 36.0, u), min(gear(g - b, R2, 18.0, t2), gear(g - c, R3, 25.0, t3)));
  col = blend(col, ink, 0.07 * fill(solid) + pen * 0.88);

  // Dimensions in the second colour.
  float dims = dimension(g - a - vec2(0.0, -0.32), -R1, R1, 480.0);
  dims = max(dims, dimension(g - c - vec2(0.0, -0.24), -R3, R3, 333.0));
  dims = max(dims, dimension(g - vec2(0.0, a.y - 0.38), a.x, c.x, floor((c.x - a.x) * 1000.0)));
  vec2 lead = g - b;
  dims = max(dims, line(segment(lead, vec2(-0.07, 0.1), vec2(-0.13, 0.15)), 0.0006));
  dims = max(dims, line(segment(lead, vec2(-0.13, 0.15), vec2(-0.21, 0.15)), 0.0006));
  dims = max(dims, number(lead - vec2(-0.2, 0.156), 240.0));
  col = blend(col, red, dims * mix(0.95, 0.9, uDark));

  // Side view of the shaft at the lower left, partly hidden behind widgets most of the time.
  vec2 s = g - at(0.17, 0.2);
  float shaft = min(box(s, vec2(0.16, 0.016)), min(box(s - vec2(-0.055, 0.0), vec2(0.014, 0.085)), box(s - vec2(0.06, 0.0), vec2(0.02, 0.046))));
  col = blend(col, ink, line(shaft, 0.0009) * 0.7);
  float centre = line(s.y, 0.0005) * step(abs(s.x), 0.2) * step(fract(s.x * 26.0), 0.7);
  col = blend(col, ink, max(centre, line(fract((s.x + s.y) * 70.0) / 70.0 - 0.007, 0.0004) * step(shaft, -0.002) * step(0.017, abs(s.y))) * 0.5);

  // Sheet border.
  float frame = -box(p, vec2(aspect * 0.5 - 0.022, 0.478));
  return blend(col, ink, line(frame, 0.0009) * 0.5);
}`,
};
