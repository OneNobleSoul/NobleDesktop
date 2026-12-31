import type { SceneSource } from '../types';

export const rainWindow: SceneSource = {
  name: { de: 'Regen am Fenster', en: 'Rain on the window' },
  tags: ['cozy', 'city', 'dark'],
  glsl: `
// Street lights out of focus behind the glass. blur 0 is sharper, 1 is seen through fog.
vec3 street(vec2 q, float blur, float t) {
  vec3 col = blend(blend(cHaze, cAccent2, 0.25), blend(cBg, cDeep, 0.35), smoothstep(-0.35, 0.5, q.y));
  col = blend(col, cDeep, mix(0.3, 0.75, uDark) * smoothstep(-0.12, -0.55, q.y));
  col = shine(col, blend(cAccent, cAccent2, 0.5), 0.16 * exp(-abs(q.y + 0.08) * 8.0));
  for (float i = 0.0; i < 3.0; i++) {
    float size = 5.6 - i * 1.5;
    vec2 g = q * size + vec2((i - 1.0) * t * 0.012, 0.0) + pick2(i) * 9.0;
    vec2 cell = floor(g - 0.5);
    for (int k = 0; k < 4; k++) {
      vec2 c = cell + vec2(k & 1, k >> 1);
      vec3 h = hash3(c + i * 31.0);
      vec2 o = g - c - 0.5 - (h.xy - 0.5) * 0.8;
      float height = (c.y + 0.5 + (h.y - 0.5) * 0.8 - pick2(i).y * 9.0) / size + 0.06;
      float shown = step(0.3 + abs(height) * 1.5, h.z);
      float r = mix(0.2, 0.48, h.x) * mix(0.7, 1.0, blur);
      float d = length(o);
      // Lenses draw a slightly brighter rim around out of focus lights.
      float disc = smoothstep(r, r * mix(0.9, 0.62, blur), d) * (0.72 + 0.5 * smoothstep(r * 0.5, r * 0.92, d));
      float tone = fract(h.z * 13.0);
      vec3 tint = tone < 0.4 ? cAccent : (tone < 0.72 ? cAccent2 : blend(cGlow, cAccent, 0.3));
      col = shine(col, tint, disc * shown * mix(0.62, 0.3, uDark) * (0.55 + 0.9 * h.x) * (0.86 + 0.14 * sin(t * 0.7 + h.y * TAU)));
    }
  }
  return col;
}

// Running drops. xy: refraction, z: water that has washed the fog away.
vec3 runners(vec2 q, float t, float seed) {
  const vec2 GRID = vec2(6.5, 1.9);
  vec2 g = q * GRID;
  float column = floor(g.x);
  float h = hash1(column + seed * 17.0);
  g.y += t * (0.03 + 0.05 * h) + h * 40.0;
  vec3 r = hash3(vec2(column, floor(g.y)) + seed);
  vec2 f = fract(g) - 0.5;
  // Drops rest, then slip a little way.
  float beat = t * (0.1 + 0.08 * r.y) + r.x * TAU;
  float y = -0.32 * sin(beat + 0.6 * sin(beat) + 0.3 * sin(beat * 2.0));
  float wander = (r.x - 0.5) * 0.5 + 0.05 * sin(q.y * 21.0 + r.z * 9.0) + 0.02 * sin(q.y * 53.0);
  vec2 o = vec2(f.x - wander, f.y - y) / GRID;
  float size = mix(0.011, 0.023, r.z);
  vec2 shape = o * vec2(1.0, o.y > 0.0 ? 0.62 : 0.95);
  float drop = smoothstep(size, size * 0.7, length(shape));
  float above = smoothstep(0.0, 0.02, o.y) * smoothstep(0.5 - y, 0.1, f.y - y);
  float trail = smoothstep(size * 0.72, size * 0.45, abs(o.x)) * above;
  // Beads the drop leaves behind.
  float row = q.y * 27.0 + r.x * 5.0;
  vec2 bead = vec2(o.x + (hash1(floor(row)) - 0.5) * size * 0.5, (fract(row) - 0.5) / 27.0);
  float small = size * (0.18 + 0.3 * hash1(floor(row) + 7.0));
  float beads = smoothstep(small, small * 0.6, length(bead)) * above;
  float shown = step(0.3, r.y);
  return vec3(shape / size * drop + bead / small * beads, max(trail * 0.75, max(drop, beads))) * shown;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.6);
  // Small drops that sit still and slowly dry.
  vec2 g = q * 21.0;
  vec3 h = hash3(floor(g) + 3.0);
  vec2 o = fract(g) - 0.5 - (h.xy - 0.5) * 0.5;
  float age = fract(h.z * 7.0 + t * 0.012);
  float r = 0.27 * h.z * h.z * smoothstep(0.0, 0.05, age) * smoothstep(1.0, 0.4, age);
  float still = smoothstep(r, r * 0.65, length(o)) * step(0.02, r);
  vec3 a = runners(q, t, 1.0);
  vec3 b = runners(q * 1.7 + 4.0, t * 1.2, 2.0);
  vec2 lens = a.xy + b.xy * (1.0 - a.z) + o / max(r, 0.02) * still;
  float clear = sat(a.z + b.z + still);

  // Drops show the street upside down, like a wide angle lens.
  float bulge = dot(lens, lens);
  vec3 col = street(p + parallax(0.2) - lens * (0.22 + 0.2 * bulge), 1.0 - clear, t);
  float fog = (1.0 - clear) * (0.5 + 0.6 * fbm2(q * 2.3 + 5.0));
  col = blend(col, blend(cHaze, cSurface, 0.5), fog * mix(0.42, 0.24, uDark));
  col = blend(col, cDeep, mix(0.35, 0.6, uDark) * smoothstep(0.35, 1.0, bulge));
  col = shine(col, cGlow, 0.8 * smoothstep(0.2, 0.05, length(lens - vec2(-0.32, 0.5))) * step(0.01, bulge));
  return col;
}`,
};
