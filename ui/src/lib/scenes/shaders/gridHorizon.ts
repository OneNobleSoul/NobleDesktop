import type { SceneSource } from '../types';

export const gridHorizon: SceneSource = {
  name: { de: 'Neonhorizont', en: 'Neon horizon' },
  tags: ['tech', 'abstract', 'dark'],
  glsl: `
const float EDGE = -0.12;

vec3 scene(vec2 uv, vec2 p, float t) {
  float up = p.y - EDGE;
  vec3 floorTone = blend(cDeep, cBg, 0.55);
  vec3 col;
  vec2 q = p + parallax(0.25);
  vec2 sun = vec2(0.0, EDGE + 0.2);
  float d = length(q - sun);
  if (up > 0.0) {
    col = blend(blend(cBg, cAccent2, mix(0.42, 0.36, uDark)), cBg, smoothstep(0.0, 0.55, up));
    col = shine(col, cAccent, 0.34 * exp(-up * 8.0));
    col = shine(col, mix(cAccent2, vec3(1.0), uDark), stars(q, 22.0, 0.34) * smoothstep(0.1, 0.4, up));
    // The sun is cut into slats that slide down slowly.
    float disc = fill(d - 0.225);
    float y = (q.y - sun.y) / 0.225;
    float slat = fract(y * 6.5 + t * 0.045);
    float gap = smoothstep(0.35, -1.0, y) * 0.72;
    float cut = smoothstep(gap - 0.02, gap + 0.02 + px * 20.0, slat);
    vec3 face = blend(cAccent, blend(cAccent2, cAccent, 0.12), smoothstep(0.75, -0.85, y));
    face = blend(face, cGlow, 0.45 * smoothstep(0.0, 1.0, y));
    col = shine(col, cAccent, 0.34 * exp(-max(d - 0.22, 0.0) * 8.5));
    col = mix(col, face, disc * max(cut, step(0.35, y)));

    // Low mountains made of lines on both sides, the middle stays open.
    float valley = smoothstep(0.24, 0.85, abs(q.x));
    float x = (p.x + parallax(0.6).x) * 7.0;
    float id = floor(x), f = fract(x);
    float ha = hash1(id + 3.0 + floor(pick(2.0) * 90.0)), hb = hash1(id + 4.0 + floor(pick(2.0) * 90.0));
    float top = mix(ha, hb, f) * 0.23 * valley;
    float slope = (hb - ha) * 0.23 * 7.0 * valley;
    float body = (up - top) / sqrt(1.0 + slope * slope);
    vec3 rock = blend(floorTone, cAccent2, 0.12 * smoothstep(0.0, 0.2, up));
    col = mix(col, rock, fill(body) * step(0.002, top));
    float wire = max(line(body, 0.0013), line((f - 0.5 - sign(f - 0.5) * 0.5) / 7.0, 0.0008) * step(body, 0.0) * 0.6);
    float brace = f - up / max(top, 1e-3);
    wire = max(wire, line(brace / 7.0 * 0.8, 0.0008) * step(body, 0.0) * 0.45);
    col = shine(col, cAccent, wire * step(0.004, top) * mix(0.9, 0.65, uDark));
  } else {
    float below = -up;
    float z = 0.13 / (below + 0.0006);
    vec2 g = vec2((p.x + parallax(1.0).x) * z * 5.2, z * 3.4 + t * 0.22);
    // Line width follows the perspective, far lines dissolve instead of flickering.
    vec2 wide = vec2(z * 5.2, z * 3.4 / (below + 0.0006)) * px;
    vec2 e = abs(fract(g + 0.5) - 0.5);
    vec2 cover = smoothstep(wide * 1.3 + 0.011, wide * 0.2 + 0.004, e) * smoothstep(0.3, 0.05, wide);
    float grid = max(cover.x, cover.y);
    vec2 halo = exp(-e * 11.0) * smoothstep(0.3, 0.05, wide);
    col = blend(blend(cBg, cAccent2, 0.38), floorTone, smoothstep(0.0, 0.3, below));
    float mirror = exp(-pow(p.x / (0.17 + below * 0.3), 2.0)) * exp(-below * 4.6);
    col = shine(col, blend(cAccent, cAccent2, 0.35), mirror * 0.42);
    vec3 neon = blend(cAccent, cAccent2, smoothstep(0.05, 0.36, below + abs(p.x) * 0.2));
    col = shine(col, neon, grid * mix(1.0, 0.85, uDark) + (halo.x + halo.y) * 0.075);
  }
  col = shine(col, blend(cAccent, cGlow, 0.5), 0.75 * exp(-abs(up) * 240.0) + 0.24 * exp(-abs(up) * 32.0));
  return col;
}`,
};
