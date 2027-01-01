import type { SceneSource } from '../types';

export const lighthouse: SceneSource = {
  name: { de: 'Leuchtturm', en: 'Lighthouse' },
  tags: ['nature', 'cozy'],
  glsl: `
const float SEA = -0.2;

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 base = at(0.7, 0.0) + vec2(0.0, 0.5);
  vec2 lamp = base + vec2(0.0, 0.222);
  vec2 q = p + parallax(0.7);
  vec3 low = blend(cHaze, cAccent2, mix(0.12, 0.35, uDark));
  vec3 beamTone = blend(cAccent, cGlow, 0.4);
  // The lamp turns once in 24 seconds. facing is 1 when the beam points at the viewer.
  float angle = t * TAU / 24.0;
  float across = cos(angle), facing = sin(angle);
  float up = p.y - SEA;

  vec3 col;
  if (up > 0.0) {
    col = blend(low, blend(cBg, cDeep, 0.35 * uDark), smoothstep(0.0, 0.62, up));
    col = shine(col, blend(cAccent2, cAccent, 0.4), 0.28 * exp(-up * 9.0));
    col = shine(col, mix(cAccent2, vec3(1.0), uDark), (stars(p + parallax(0.1), 19.0, 0.36) + 0.5 * stars(p * rot(0.8), 36.0, 0.3)) * smoothstep(0.08, 0.4, up));
    // Torn clouds, the beam lights them from below.
    float cloud = fbm4(vec2(p.x * 1.25 - t * 0.007, up * 4.6 - p.x * 0.35) + 2.0);
    float cover = smoothstep(0.47, 0.75, cloud) * smoothstep(0.02, 0.18, up);
    vec3 grey = blend(blend(low, cBg, 0.4), blend(cAccent2, cGlow, 0.3), 0.3 * smoothstep(0.9, 0.5, cloud));
    col = blend(col, grey, cover * 0.6);
  } else {
    float below = -up;
    float z = 0.36 / (below + 0.012);
    vec2 w = vec2(p.x * z, z) * 2.4 + pick2(2.0) * 30.0;
    float a = noise(w * vec2(0.9, 1.9) + vec2(t * 0.1, t * 0.3));
    float b = noise(w * vec2(2.3, 5.2) + vec2(-t * 0.16, t * 0.45) + a * 1.6);
    float wave = a * 0.55 + b * 0.45;
    col = blend(blend(low, cDeep, 0.35), blend(cDeep, cAccent2, 0.1), smoothstep(0.0, 0.3, below));
    col = blend(col, blend(low, cGlow, 0.3), 0.42 * smoothstep(0.52, 0.72, wave) * exp(-below * 2.2));
    col = blend(col, blend(cAccent2, cAccent, 0.4), 0.25 * exp(-below * 40.0));
    // Glitter below the lamp.
    float path = exp(-pow((p.x - lamp.x + 0.02) / (0.045 + below * 0.3), 2.0));
    col = shine(col, beamTone, path * smoothstep(0.45, 0.72, wave) * (0.35 + 0.5 * sat(facing)) * 0.9);
  }

  // Beam and counter beam as soft cones that shorten when they turn towards us.
  vec2 r = q - lamp;
  for (float s = -1.0; s <= 1.0; s += 2.0) {
    float side = s * across;
    float x = r.x * sign(side);
    float reach = 0.05 + 1.65 * abs(side);
    float open = mix(0.3, 0.055, abs(side));
    float wide = 0.007 + max(x, 0.0) * open;
    float cone = exp(-pow((r.y + 0.03 * x) / wide, 2.0)) * smoothstep(-0.004, 0.02, x) * smoothstep(reach, 0.0, x);
    float haze = 0.75 + 0.5 * noise(vec2(q.x * 3.0 - t * 0.03, q.y * 5.0));
    col = shine(col, beamTone, cone * haze * mix(0.65, 0.5, uDark) * (0.65 + 0.35 * s * facing));
  }

  // Cliff with grass on top. Its edge falls steeply into the sea.
  float o = q.x - base.x;
  float top = base.y + 0.004 - 0.05 * smoothstep(0.02, 0.4, o) * sin(o * 5.0) + 0.012 * (ridge(q.x * 16.0) - 0.5);
  float rough = (noise1(q.y * 26.0) - 0.5) * 0.07 + (noise1(q.y * 75.0 + 4.0) - 0.5) * 0.022;
  float wall = -0.115 - (base.y - q.y) * 0.22 - o + rough;
  float cliff = max(q.y - top, wall);
  float crack = noise(vec2(q.x * 9.0 + rough * 6.0, q.y * 34.0)) * 0.6 + noise(q * vec2(34.0, 60.0)) * 0.4;
  // Surf breaks along the foot of the cliff.
  float swell = 0.022 + 0.012 * sin(t * 0.45 + q.y * 9.0);
  float foam = smoothstep(swell + 0.02, 0.0, wall + 0.05 * (noise(vec2(q.x * 26.0, q.y * 60.0 - t * 0.35)) - 0.5)) * smoothstep(0.0, 0.03, SEA - q.y);
  col = blend(col, blend(cGlow, low, 0.25), foam * 0.75);
  vec3 stone = blend(blend(cDeep, low, mix(0.28, 0.2, uDark)), blend(low, cAccent, 0.25), 0.5 * smoothstep(0.4, 0.8, crack) * mix(0.35, 1.0, smoothstep(0.3, -0.05, o + 0.1)));
  stone = blend(stone, blend(blend(cAccent2, cDeep, 0.55), cAccent, 0.25), 0.8 * smoothstep(0.035, 0.0, top - q.y + 0.02 * noise1(q.x * 70.0)));
  stone = blend(stone, cDeep, 0.5 * smoothstep(0.1, 0.4, top - q.y));

  // Keeper's house behind the tower.
  vec2 h = q - base - vec2(0.115, 0.0);
  float house = max(abs(h.x) - 0.052, max(h.y - 0.045, -h.y - 0.03));
  float roof = max(max(abs(h.x) - 0.062, 0.043 - h.y), h.y - 0.083 + abs(h.x) * 0.62);
  float chimney = box(h - vec2(0.03, 0.077), vec2(0.006, 0.018));
  vec3 plaster = mix(blend(cSurface, vec3(1.0), 0.3), blend(cText, cHaze, 0.68), uDark);
  col = mix(col, blend(cDeep, cAccent, 0.35), fill(min(roof, chimney)));
  col = mix(col, blend(plaster, cDeep, 0.25 + 0.2 * smoothstep(-0.05, 0.05, h.x)), fill(house));
  vec2 win = vec2(abs(h.x) - 0.024, h.y - 0.02);
  col = mix(col, blend(cAccent, cGlow, 0.5), fill(box(win, vec2(0.008, 0.0095))));
  col = shine(col, cAccent, 0.16 * exp(-length(h - vec2(0.0, 0.02)) * 26.0));

  // Tower with bands, gallery and lantern room.
  vec2 l = q - base;
  float k = sat(l.y / 0.2);
  float half1 = mix(0.031, 0.0205, k);
  float tower = max(abs(l.x) - half1, max(l.y - 0.2, -l.y - 0.02));
  float band = step(0.5, fract(l.y / 0.08 + 0.02));
  vec3 paint = band > 0.5 ? blend(cAccent, cDeep, 0.12) : plaster;
  float round1 = l.x / half1;
  paint = blend(paint, cDeep, 0.5 * smoothstep(-0.35, 1.0, round1) + 0.14 * smoothstep(-0.7, -1.0, round1));
  col = mix(col, paint, fill(tower));
  float slit = min(box(l - vec2(-0.003, 0.06), vec2(0.0032, 0.007)), box(l - vec2(-0.003, 0.14), vec2(0.0032, 0.007)));
  col = mix(col, blend(cAccent, cGlow, 0.5), fill(slit));
  float gallery = box(l - vec2(0.0, 0.203), vec2(0.0285, 0.0035));
  float rail = max(abs(abs(l.x) - 0.027) - 0.0007, abs(l.y - 0.211) - 0.008);
  float cap = max(max(abs(l.x) - 0.0195, 0.239 - l.y), l.y - 0.264 + abs(l.x) * 1.15);
  float tip = segment(l, vec2(0.0, 0.26), vec2(0.0, 0.28)) - 0.0009;
  col = mix(col, blend(cAccent, cGlow, 0.72), fill(box(l - vec2(0.0, 0.222), vec2(0.0145, 0.0175))));
  float bars = line(abs(abs(l.x) - 0.0072), 0.0006) * step(abs(l.y - 0.222), 0.0175);
  col = mix(col, cDeep, 0.75 * bars);
  col = mix(col, blend(cDeep, cAccent, mix(0.18, 0.42, uDark)), max(fill(gallery), max(fill(rail), max(fill(cap), fill(tip)))));
  col = mix(col, stone, fill(cliff));


  // The lamp itself, with a flash when it looks at the viewer.
  float d = length(r);
  float flash = pow(sat(abs(facing)), 24.0);
  return shine(col, beamTone, exp(-d * 42.0) * 0.9 + exp(-d * 11.0) * (0.14 + 0.32 * flash) + exp(-abs(r.y) * 260.0 - abs(r.x) * 9.0) * flash * 0.5);
}`,
};
