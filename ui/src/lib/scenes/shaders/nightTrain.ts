import type { SceneSource } from '../types';

export const nightTrain: SceneSource = {
  name: { de: 'Nachtzug', en: 'Night train' },
  tags: ['city', 'cozy', 'dark'],
  still: 1207,
  glsl: `
const float DECK = -0.045;
const float RIVER = -0.3;
const float ARCH = 0.205;

vec3 view(vec2 q, float t) {
  float up = q.y - RIVER;
  vec3 low = blend(cHaze, cAccent2, 0.3);
  vec3 lamp = blend(cAccent, cGlow, 0.35);
  vec3 col = blend(low, blend(cBg, cDeep, 0.25 * uDark), smoothstep(0.1, 0.75, up));
  vec2 m = q + parallax(0.1) - at(0.3, 0.76);
  float md = length(m);
  col = shine(col, mix(cAccent2, vec3(1.0), uDark), stars(q + parallax(0.05), 20.0, 0.34) * smoothstep(0.25, 0.6, up) * step(0.09, md));
  col = shine(col, blend(cGlow, cAccent2, 0.35), 0.34 * exp(-max(md - 0.07, 0.0) * 6.0));
  float seas = noise(m * 21.0 + 4.0) * 0.6 + noise(m * 47.0) * 0.4;
  vec3 moon = blend(blend(cGlow, vec3(1.0), 0.3), blend(cGlow, cAccent2, 0.55), 0.4 * smoothstep(0.45, 0.7, seas));
  col = mix(col, moon, fill(md - 0.07));
  float cloud = fbm3(vec2(q.x * 1.2 - t * 0.005, q.y * 7.0) + 4.0);
  col = blend(col, blend(low, cGlow, 0.14), 0.62 * smoothstep(0.5, 0.75, cloud) * smoothstep(0.62, 0.3, abs(q.y - 0.22) * 2.6));

  // Hills with fog in the valleys and a few lights of a village.
  for (float i = 0.0; i < 3.0; i++) {
    vec2 h = q + parallax(0.25 + i * 0.15);
    float top = RIVER + 0.27 - 0.075 * i + (0.24 - 0.05 * i) * (ridge(h.x * (1.25 + 0.5 * i) + pick(i) * 20.0 + i * 3.0) - 0.4);
    vec3 hill = blend(low, blend(cDeep, cAccent2, 0.12), 0.42 + 0.24 * i);
    hill = blend(hill, low, 0.5 * smoothstep(0.03, 0.22, top - q.y));
    if (i == 1.0) {
      vec2 g = vec2(h.x * 46.0, (q.y - RIVER) * 60.0);
      vec3 r = hash3(floor(g) + 8.0);
      float village = exp(-pow((h.x - at(0.2, 0.0).x) * 5.0, 2.0)) * step(0.01, top - q.y) * smoothstep(0.17, 0.1, top - q.y);
      hill = shine(hill, lamp, smoothstep(0.3, 0.05, length(fract(g) - 0.3 - 0.4 * r.xy)) * step(0.72, r.z) * village * 0.9);
    }
    col = mix(col, hill, fill(q.y - top));
  }

  // Viaduct: round arches on slim piers, moonlight falls from the left.
  vec2 v = q + parallax(0.8);
  float x = mod(v.x, ARCH) - ARCH * 0.5;
  const float HOLE = 0.079;
  float spring = DECK - 0.03 - HOLE;
  float opening = v.y > spring ? length(vec2(x, v.y - spring)) - HOLE : abs(x) - HOLE;
  float bridge = max(v.y - DECK, -opening);
  bridge = min(bridge, max(abs(v.y - DECK + 0.004) - 0.0055, -1.0));
  vec3 stone = blend(blend(cDeep, cAccent2, 0.16), low, 0.16);
  vec2 brick = vec2(v.x * 58.0 + 0.5 * mod(floor(v.y * 88.0), 2.0), v.y * 88.0);
  stone = blend(stone, low, 0.13 * hash(floor(brick)));
  stone = blend(stone, blend(cGlow, cAccent2, 0.45), 0.36 * smoothstep(0.012, 0.0, opening) * step(0.0, x) + 0.24 * smoothstep(0.009, 0.0, DECK + 0.0015 - v.y) );
  stone = blend(stone, low, 0.45 * smoothstep(0.2, 0.0, v.y - RIVER));
  col = mix(col, stone, fill(bridge));
  float ringStones = line(opening - 0.006, 0.0055) * step(spring, v.y);
  col = blend(col, blend(low, cGlow, 0.25), 0.2 * ringStones * step(0.4, fract(atan(x, v.y - spring) * 9.0)));

  // The train needs a good minute for the crossing, then the bridge rests for a while.
  float trip = mod(t, 96.0) / 96.0;
  float head = (trip * 1.9 - 0.65) * (aspect + 1.3) - 0.5 * aspect;
  const float WAGON = 0.232;
  const float CARS = 5.0;
  vec2 w = vec2(head - v.x, v.y - DECK);
  if (w.x > -0.6 && w.x < CARS * WAGON + 0.1 && abs(w.y - 0.03) < 0.12) {
    float car = floor(w.x / WAGON);
    float lx = w.x - (car + 0.5) * WAGON;
    float half1 = WAGON * 0.5 - 0.0035;
    float nose = car == 0.0 ? 0.62 * max(w.y - 0.012, 0.0) * step(lx, 0.0) : 0.0;
    float body = max(abs(lx + nose * 0.5) - half1 + nose * 0.5, abs(w.y - 0.034) - 0.0225) - 0.002;
    if (car < 0.0 || car >= CARS) body = 1.0;
    float couple = max(max(-w.x + 0.02, w.x - CARS * WAGON + 0.02), abs(w.y - 0.016) - 0.0045);
    vec3 paint = blend(blend(cAccent2, cDeep, mix(0.3, 0.52, uDark)), cGlow, 0.24 * smoothstep(0.048, 0.056, w.y));
    paint = blend(paint, cDeep, 0.5 * smoothstep(0.02, 0.012, w.y));
    paint = blend(paint, cAccent, 0.85 * line(w.y - 0.0215, 0.0012));
    float cell = (lx + half1) / (2.0 * half1) * 9.0;
    vec2 pane = vec2((fract(cell) - 0.5) * 2.0 * half1 / 9.0, w.y - 0.0375);
    float window = box(pane, vec2(0.0083, 0.0068)) - 0.0012;
    if (car == 0.0 && cell < 2.0) window = box(vec2(lx + half1 - 0.03, w.y - 0.04), vec2(0.0085, 0.0062)) - 0.001;
    float lit = 0.72 + 0.28 * hash1(floor(cell) + car * 11.0);
    // Heads of a few passengers.
    float guest = length(vec2(pane.x + 0.003, pane.y + 0.0052)) - 0.0034;
    float seat = step(0.62, hash1(floor(cell) * 3.0 + car * 17.0 + 2.0));
    vec3 room = blend(lamp, cDeep, 0.6 * fill(guest) * seat) * lit;
    paint = mix(paint, room * mix(1.0, 1.12, uDark), fill(window));
    col = mix(col, cDeep, fill(couple));
    float wheel = length(vec2(abs(abs(lx) - half1 * 0.68) - 0.0125, w.y - 0.0065)) - 0.0062;
    col = mix(col, cDeep, fill(car >= 0.0 && car < CARS ? wheel : 1.0));
    col = mix(col, paint, fill(body));
    // Light from the windows falls on the parapet and into the air.
    float along = smoothstep(-0.07, 0.08, w.x) * smoothstep(CARS * WAGON + 0.07, CARS * WAGON - 0.08, w.x);
    col = shine(col, lamp, along * (0.17 * max(exp(-abs(w.y - 0.036) * 34.0) - 0.03, 0.0) + 0.3 * exp(-abs(w.y + 0.003) * 260.0)));
    vec2 beam = vec2(-w.x - 0.004, w.y - 0.022);
    float cone = smoothstep(0.006 + beam.x * 0.13, 0.0, abs(beam.y + beam.x * 0.03)) * smoothstep(0.0, 0.01, beam.x) * max(exp(-beam.x * 5.5) - 0.045, 0.0);
    col = shine(col, blend(lamp, cGlow, 0.5), cone * 0.6 + 0.9 * exp(-length(beam) * 130.0));
  }
  // Fog drifts between the piers.
  float fog = noise(vec2(q.x * 1.7 + t * 0.018, q.y * 6.0 + 2.0));
  return blend(col, blend(low, cGlow, 0.16), 0.55 * smoothstep(0.17, 0.0, up) * smoothstep(0.25, 0.75, fog));
}

vec3 scene(vec2 uv, vec2 p, float t) {
  float depth = RIVER - p.y;
  vec2 q = p;
  float ripple = 0.0;
  if (depth > 0.0) {
    ripple = noise(vec2(p.x * 8.0, depth * 240.0 / (0.6 + depth * 7.0) - t * 0.4)) - 0.5;
    // The river shows a flattened picture, so the lit train still fits into it.
    q = vec2(p.x + ripple * 0.016, RIVER + depth * 1.75 + ripple * (0.01 + depth * 0.3));
  }
  vec3 col = view(q, t);
  if (depth > 0.0) {
    col = blend(col, blend(cDeep, cAccent2, 0.06), mix(0.25, 0.55, sat(depth * 5.0)) * mix(0.6, 1.0, uDark));
    col = blend(col, blend(cHaze, cGlow, 0.3), 0.16 * smoothstep(0.12, 0.4, ripple));
  }
  return blend(col, blend(cHaze, cGlow, 0.2), 0.3 * exp(-abs(p.y - RIVER) * 90.0));
}`,
};
