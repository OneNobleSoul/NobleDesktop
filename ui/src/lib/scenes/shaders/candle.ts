import type { SceneSource } from '../types';

export const candle: SceneSource = {
  name: { de: 'Kerzenlicht', en: 'Candlelight' },
  tags: ['cozy', 'calm', 'dark'],
  glsl: `
vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.6);
  const float TABLE = -0.27;
  vec2 foot = at(0.68, 0.0) + vec2(0.0, TABLE + 0.5);
  // Calm flicker without jumps.
  float breath = noise1(t * 1.1) * 0.6 + noise1(t * 2.7 + 9.0) * 0.4;
  float power = 0.88 + 0.16 * breath;
  vec2 wick = foot + vec2(0.0, 0.335);
  vec3 fire = blend(cAccent, cGlow, 0.35);
  vec3 dim = mix(blend(cHaze, cAccent, 0.18), blend(cBg, cDeep, 0.45), uDark);

  // Wall with the glow of the flame and the soft shadow of a window cross.
  float d = length((p + parallax(0.2) - wick) * vec2(0.9, 1.0));
  vec3 col = blend(dim, blend(cBg, cAccent2, 0.18), 0.5 * smoothstep(-0.5, 0.6, p.x + p.y));
  col = shine(col, blend(cAccent, cAccent2, smoothstep(0.1, 0.9, d) * 0.6), (0.52 * exp(-d * 2.9) + 0.13 * exp(-d * 1.1)) * power);
  vec2 w = (p + parallax(0.15) - at(0.2, 0.66)) * rot(-0.06);
  float pane = max(box(vec2(abs(w.x) - 0.088, abs(w.y) - 0.105), vec2(0.075, 0.092)), -0.02);
  col = shine(col, blend(cAccent2, cHaze, 0.5), 0.2 * smoothstep(0.03, -0.02, pane));

  // Table top with grain and a mirrored flame.
  float below = TABLE + 0.012 - q.y;
  if (below > 0.0) {
    float z = 1.0 / (below + 0.28);
    float grain = noise(vec2(q.x * z * 3.0, z * 34.0)) * 0.6 + noise(vec2(q.x * z * 9.0, z * 95.0)) * 0.4;
    vec3 top = blend(blend(cDeep, cAccent, mix(0.42, 0.13, uDark)), cDeep, grain * 0.6);
    float spill = exp(-length(vec2(q.x - foot.x, below * 2.3)) * 3.6);
    top = shine(top, fire, 0.36 * spill * power * (0.75 + 0.5 * grain));
    float mirror = exp(-pow((q.x - foot.x) / (0.02 + below * 0.1), 2.0)) * smoothstep(0.02, 0.12, below) * smoothstep(0.36, 0.1, below);
    top = shine(top, fire, 0.4 * mirror * (0.6 + 0.6 * grain));
    // Shadows of holder and cup.
    float shade = smoothstep(0.06, -0.02, length((q - foot - vec2(0.0, -0.02)) * vec2(0.42, 1.7)) - 0.045);
    top = blend(top, cDeep, 0.72 * shade);
    vec2 cs = (q - foot - vec2(-0.36, -0.035)) * vec2(0.36, 1.5);
    top = blend(top, cDeep, 0.6 * smoothstep(0.05, -0.02, length(cs) - 0.045));
    col = mix(col, top, smoothstep(0.0, 0.003, below));
  }

  // Cup with steam, lit from the right by the candle.
  vec2 c = q - foot - vec2(-0.27, 0.052);
  float cup = box(vec2(c.x * (1.0 + 0.5 * (0.05 - c.y) * 1.4), c.y), vec2(0.058, 0.066)) - 0.008;
  float handle = abs(length((c + vec2(0.075, -0.002)) * vec2(1.0, 0.9)) - 0.03) - 0.0065;
  float mug = min(cup, handle);
  vec3 clay = blend(blend(cAccent2, cDeep, mix(0.35, 0.72, uDark)), blend(cAccent2, fire, 0.6), smoothstep(-0.02, 0.07, c.x) * 0.72 * power);
  clay = blend(clay, cDeep, 0.35 * smoothstep(0.0, -0.09, c.y));
  clay = blend(clay, cGlow, 0.28 * line(c.y - 0.038, 0.004) + 0.4 * smoothstep(0.012, 0.0, abs(c.x - 0.052)) * smoothstep(-0.06, 0.0, c.y));
  col = mix(col, clay, fill(mug));
  float lip = length(vec2(c.x, (c.y - 0.073) * 4.6)) - 0.063;
  col = mix(col, blend(cDeep, fire, 0.25 + 0.25 * smoothstep(-0.05, 0.05, c.x)), fill(lip));
  col = blend(col, fire, 0.7 * line(lip, 0.0016));
  vec2 s = c - vec2(0.0, 0.08);
  if (s.y > 0.0) {
    float drift = 0.05 * (noise(vec2(s.y * 6.0 - t * 0.1, 3.0)) - 0.5) * smoothstep(0.0, 0.15, s.y) * 2.0;
    float veil = noise(vec2((s.x - drift) * 24.0, s.y * 9.0 - t * 0.22)) * smoothstep(0.045 + s.y * 0.14, 0.0, abs(s.x - drift));
    col = shine(col, blend(cGlow, cHaze, 0.45), 0.34 * veil * smoothstep(0.34, 0.03, s.y) * smoothstep(0.0, 0.03, s.y));
  }

  // Holder: a flat dish with a ring.
  vec2 h = q - foot;
  vec3 brass = blend(blend(cAccent, cDeep, 0.55), blend(cAccent, cGlow, 0.3), 0.5 + 0.5 * sin(h.x * 42.0 + 1.2));
  float dish = max(length(vec2(h.x, (h.y - 0.021) * 4.8)) - 0.112, h.y - 0.024);
  float ring = abs(length((h - vec2(0.122, 0.016)) * vec2(1.0, 1.15)) - 0.023) - 0.005;
  col = mix(col, blend(brass, cDeep, 0.35), fill(ring));
  col = mix(col, blend(brass, cDeep, 0.55 * smoothstep(0.02, -0.01, h.y)), fill(dish));
  float inner = length(vec2(h.x, (h.y - 0.022) * 5.4)) - 0.106;
  col = mix(col, blend(blend(cAccent, cDeep, 0.5), fire, 0.55 * exp(-abs(h.x) * 14.0)), fill(inner));
  col = blend(col, cGlow, 0.5 * line(inner, 0.001));

  // Wax body, light shines through its upper end.
  float body = box(h - vec2(0.0, 0.165), vec2(0.036, 0.148)) - 0.004;
  float drip = min(segment(h, vec2(0.031, 0.31), vec2(0.034, 0.215)) - 0.0085, segment(h, vec2(-0.024, 0.31), vec2(-0.03, 0.262)) - 0.0095);
  vec3 wax = mix(blend(cSurface, vec3(1.0), 0.4), blend(cText, cAccent, 0.18), uDark);
  float through = smoothstep(0.02, 0.32, h.y);
  float round1 = 1.0 - pow(abs(h.x) / 0.042, 2.2) * 0.62;
  wax = blend(blend(wax, blend(cDeep, cAccent2, 0.3), mix(0.32, 0.78, uDark)), blend(wax, fire, 0.55), through * through * power);
  wax = blend(wax, cDeep, (1.0 - round1) * mix(0.35, 0.55, uDark));
  col = mix(col, wax, fill(min(body, drip)));
  float pool = length(vec2(h.x, (h.y - 0.316) * 4.2)) - 0.0375;
  col = mix(col, blend(fire, cGlow, 0.55), fill(pool));

  // Flame: a drop that leans and stretches with the air.
  vec2 f = p + parallax(0.6) - wick;
  f.x -= (noise1(t * 0.9 + 20.0) - 0.5) * 0.55 * f.y * smoothstep(0.0, 0.12, f.y);
  col = mix(col, cDeep, fill(segment(f, vec2(0.0, -0.022), vec2(0.0015, 0.006)) - 0.0017));
  float tall = 0.118 + 0.016 * breath;
  float k = sat((f.y + 0.014) / tall);
  float width = 0.0215 * sqrt(k) * pow(1.0 - k, 0.72) * 1.75;
  float flame = (abs(f.x) - width) * 0.85;
  if (f.y < -0.014 || f.y > tall - 0.014) flame = 0.02;
  float inside = smoothstep(0.0012, -0.005, flame);
  vec3 heat = blend(blend(cAccent, cGlow, 0.45), cGlow, smoothstep(0.9, 0.35, k) * smoothstep(0.0, -0.011, flame));
  heat = blend(heat, cAccent2, 0.6 * smoothstep(0.24, 0.02, k));
  float halo = length(f - vec2(0.0, 0.045));
  col = shine(col, fire, (0.62 * exp(-halo * 17.0) + 0.2 * exp(-halo * 5.5)) * power);
  return mix(col, heat * mix(1.0, 1.35, uDark), inside * mix(0.96, 0.72 + 0.28 * smoothstep(0.1, 0.35, k), 1.0));
}`,
};
