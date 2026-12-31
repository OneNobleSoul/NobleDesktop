import type { SceneSource } from '../types';
import { GLYPHS } from './glyphs';

export const terminalRain: SceneSource = {
  name: { de: 'Zeichenregen', en: 'Falling code' },
  tags: ['tech', 'dark'],
  glsl: `${GLYPHS}
// One sheet of falling characters. near 0..1 controls glow and sharpness.
vec3 sheet(vec2 q, float t, float seed, float near) {
  vec2 cell = floor(q);
  vec2 f = q - cell;
  vec3 h = hash3(vec2(cell.x + pick(seed) * 300.0, seed));
  vec3 sum = vec3(0.0);
  // Two drops per column with different speeds.
  for (float i = 0.0; i < 2.0; i++) {
    float speed = mix(1.6, 5.2, i == 0.0 ? h.x : h.z);
    float gap = mix(34.0, 60.0, h.y);
    float behind = mod(cell.y + t * speed + (h.z + i * 0.47) * 300.0, gap);
    float fade = exp(-behind * mix(0.1, 0.19, h.x));
    float head = step(behind, 1.0);
    float turn = floor(t * mix(0.15, 0.9, hash(cell)) + behind * 0.02);
    int id = int(hash(cell + vec2(turn * 3.1, seed + i * 9.0)) * 32.0);
    float ink = glyph(id, f);
    sum += vec3(ink * fade, ink * head, fade);
  }
  return sum;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec3 col = blend(cDeep, cBg, mix(1.0, 0.55, uDark));
  vec2 glow = p - at(0.86, 0.62);
  col = blend(col, blend(cHaze, cAccent, 0.35), 0.5 * exp(-dot(glow, glow) * 1.6));

  // A distant wall straight ahead.
  vec3 far = sheet((p + parallax(0.2)) * 46.0 * vec2(1.25, 1.0), t * 0.8, 1.0, 0.0);
  col = shine(col, blend(cAccent2, cHaze, 0.35), far.x * mix(0.42, 0.3, uDark) * smoothstep(-0.9, 0.6, p.x / aspect * 2.0));

  // The main wall turns away from the viewer: large at the right edge, tiny at the left.
  float x = p.x / aspect + 0.5 + parallax(0.6).x;
  float z = 1.0 / mix(0.3, 1.0, x);
  vec2 q = vec2(x * z * 58.0 * aspect, (p.y + parallax(0.6).y) * z * 12.5);
  vec3 wall = sheet(q, t, 2.0, 1.0);
  float light = smoothstep(0.02, 0.75, x);
  vec3 body = blend(cAccent, cAccent2, 0.55 * smoothstep(0.8, 0.1, x));
  col = shine(col, body, wall.z * 0.075 * light);
  // Scan lines of an old tube inside the large characters.
  float scan = 0.82 + 0.18 * sin(q.y * TAU * 7.0) * smoothstep(0.4, 1.0, x);
  col = mix(col, mix(blend(col, body, 0.9), body, uDark), sat(wall.x * light * scan * 1.05));
  col = mix(col, mix(blend(cAccent, cText, 0.75), cGlow, uDark), sat(wall.y) * light);
  // Vignette keeps the left and the corners calm.
  return blend(col, mix(cBg, cDeep, uDark), 0.45 * smoothstep(0.35, 1.05, length((p - vec2(0.25, 0.0)) * vec2(0.75, 1.0))));
}`,
};
