import type { SceneSource } from '../types';
import { GLYPHS } from './glyphs';

export const circuits: SceneSource = {
  name: { de: 'Leiterbahnen', en: 'Circuits' },
  tags: ['tech', 'dark'],
  glsl: `${GLYPHS}
const float PITCH = 0.0165;

// Traces that leave one side of the chip and fan out in 45 degree bends. x: copper, y: running signal.
vec2 bundle(vec2 q, float side, float t) {
  vec2 best = vec2(0.0);
  for (float i = 0.0; i < 8.0; i++) {
    vec3 h = hash3(vec2(i, side * 5.0 + 1.0) + floor(uSeed.xy * 90.0));
    float y0 = (i + 0.5) * PITCH;
    float turn = 0.045 + (7.0 - i) * 0.0135;
    float rise = 0.03 + i * 0.03 + 0.02 * h.x;
    float turn2 = turn + rise + 0.09 + 0.05 * (7.0 - i) * (0.4 + h.y);
    float rise2 = 0.02 + i * 0.022;
    float x = q.x;
    float y = y0 + clamp(x - turn, 0.0, rise) + clamp(x - turn2, 0.0, rise2);
    bool diagonal = (x > turn && x < turn + rise) || (x > turn2 && x < turn2 + rise2);
    float d = abs(q.y - y) * (diagonal ? 0.7071 : 1.0);
    // Some traces end in a drilled pad, the rest runs off the board.
    float end = h.z < 0.6 ? turn2 + rise2 + 0.04 + 0.5 * h.x : 9.0;
    float on1 = step(0.0, x) * step(x, end);
    float copper = line(d, 0.0019) * on1;
    vec2 pad = vec2(x - end, q.y - y0 - rise - rise2);
    copper = max(copper, line(length(pad) - 0.0055, 0.0021));
    float run = mod(t * (0.1 + 0.09 * h.y) - x - (y - y0) * 0.414 + h.x * 3.0, 1.1 + h.z);
    float pulse = exp(-run * 15.0) * smoothstep(0.0, 0.01, run) * on1;
    best = max(best, vec2(copper, pulse * smoothstep(0.0095, 0.0, d)));
  }
  return best;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.4);
  vec3 board = mix(blend(cBg, cAccent, 0.12), blend(cBg, blend(cAccent, cDeep, 0.6), 0.45), uDark);
  vec3 col = blend(board, mix(cHaze, cDeep, uDark), 0.6 * smoothstep(0.15, 1.15, length(p - at(0.66, 0.5))));

  // Quiet inner layer: a hatched ground plane with older traces.
  vec2 w = q * 15.0;
  float weave = line(fract(w.x + w.y) - 0.5, 0.05) + line(fract(w.x - w.y) - 0.5, 0.05);
  col = blend(col, blend(cAccent, cHaze, 0.5), 0.05 * weave * smoothstep(0.45, 0.6, fbm2(q * 1.6 + 4.0)));

  vec2 c = q - at(0.66, 0.5);
  const float HALF = 0.145;
  vec2 a = abs(c);
  bool wide = a.x > a.y;
  vec2 f = wide ? vec2(a.x - HALF, a.y) : vec2(a.y - HALF, a.x);
  float side = (wide ? 0.0 : 2.0) + (c.x > 0.0 ? 1.0 : 0.0) + (c.y > 0.0 ? 4.0 : 0.0);
  vec2 wire = bundle(f, side, t);
  vec3 metal = blend(blend(cAccent, cHaze, 0.45), cDeep, mix(0.05, 0.4, uDark));
  col = blend(col, cDeep, 0.35 * smoothstep(0.0, 1.0, bundle(f + vec2(0.004, 0.003), side, 0.0).x) * uDark);
  col = blend(col, metal, wire.x * mix(0.75, 0.85, uDark));
  vec3 spark = side == 1.0 || side == 6.0 || side == 4.0 ? cAccent2 : cAccent;
  col = shine(col, mix(blend(spark, cDeep, 0.2), blend(spark, cGlow, 0.3), uDark), wire.y * mix(1.2, 1.0, uDark));

  // Small parts on a grid, well away from the chip.
  vec2 g = q * vec2(5.2, 7.4) + 0.31;
  vec3 h = hash3(floor(g) + 17.0);
  vec2 o = (fract(g) - 0.5) / vec2(5.2, 7.4);
  float room = step(0.72, h.z) * step(0.5, max(abs((floor(g.x) + 0.19) / 5.2 - at(0.66, 0.5).x), abs((floor(g.y) + 0.19) / 7.4) * 1.35));
  if (h.x < 0.5) o = o.yx;
  float part = box(o, vec2(0.017, 0.0085)) + (1.0 - room);
  col = blend(col, cDeep, 0.5 * smoothstep(0.012, 0.0, part));
  col = mix(col, blend(cDeep, cHaze, mix(0.25, 0.32, uDark)), fill(part));
  col = mix(col, blend(cMuted, cGlow, 0.4), fill(part) * step(0.0115, abs(o.x)));

  // The chip: pins, package, and a lit die with a fine pattern.
  float body = box(c, vec2(HALF - 0.012)) - 0.004;
  vec2 pin = vec2(f.x, abs(fract(f.y / PITCH) - 0.5) * PITCH);
  float leg = box(pin - vec2(-0.004, 0.0), vec2(0.013, 0.0042)) + step(8.0 * PITCH, f.y);
  col = mix(col, blend(cMuted, cGlow, 0.45), fill(leg));
  col = blend(col, cDeep, 0.6 * smoothstep(0.03, 0.0, body) * (1.0 - fill(leg)));
  vec3 shell = blend(blend(cDeep, cHaze, mix(0.18, 0.3, uDark)), cGlow, 0.08 * smoothstep(-0.2, 0.2, c.y - c.x));
  col = mix(col, shell, fill(body));
  col = blend(col, cGlow, 0.35 * line(body + 0.006, 0.0007));
  float mark = length(c - vec2(-0.112, 0.112)) - 0.0065;
  col = blend(col, cDeep, 0.6 * fill(mark));
  float die = box(c, vec2(0.066)) - 0.003;
  vec2 cell = floor((c + 0.066) / 0.0055);
  float busy = hash(cell + floor(t * 0.5 + hash(cell) * 8.0));
  vec2 mosaic = abs(fract((c + 0.066) / 0.0055) - 0.5);
  float beat = 0.75 + 0.25 * sin(t * 0.6);
  vec3 core = blend(blend(cAccent, cDeep, 0.72), blend(cAccent, cGlow, 0.35), busy * busy * smoothstep(0.5, 0.3, max(mosaic.x, mosaic.y)) * beat);
  col = shine(col, cAccent, 0.32 * exp(-max(die, 0.0) * 26.0) * beat);
  col = mix(col, core, fill(die));
  col = blend(col, cGlow, 0.7 * line(die, 0.001));
  return shine(col, cAccent, 0.05 * exp(-length(c) * 3.0) * beat);
}`,
};
