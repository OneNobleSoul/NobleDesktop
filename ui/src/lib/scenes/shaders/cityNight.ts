import type { SceneSource } from '../types';

export const cityNight: SceneSource = {
  name: { de: 'Stadt bei Nacht', en: 'City at night' },
  tags: ['city', 'dark'],
  glsl: `
const float QUAY = -0.3;

// One row of houses. Returns coverage in w and the colour in rgb.
vec4 houses(vec2 q, float i, float t) {
  float near = i / 3.0;
  float cells = mix(17.0, 8.0, near);
  float x = q.x * cells + pick(i + 2.0) * 50.0;
  float id = floor(x);
  vec3 h = hash3(vec2(id, i * 7.0));
  float cluster = exp(-pow(((id + 0.5 - pick(i + 2.0) * 50.0) / cells / aspect - mix(0.2, 0.3, near)) * 3.2, 2.0));
  float tall = mix(0.12, 0.07, near) + h.x * mix(0.17, 0.12, near) + cluster * h.y * mix(0.32, 0.13, near);
  // Some roofs step back or carry a mast.
  float f = fract(x) - 0.5;
  tall += h.z > 0.55 && abs(f) < 0.26 ? 0.022 : 0.0;
  float mast = h.z > 0.8 ? segment(vec2(f / cells, q.y - QUAY), vec2(0.0, tall), vec2(0.0, tall + 0.05)) - 0.0008 : 1.0;
  float body = q.y - QUAY - tall;
  float cover = max(fill(body), fill(mast));
  if (cover <= 0.0) return vec4(0.0);

  vec3 wall = blend(blend(cHaze, cAccent2, 0.3), cDeep, mix(0.35, 0.96, near));
  wall = blend(wall, blend(cAccent, cAccent2, 0.5), 0.3 * (1.0 - near) * smoothstep(0.3, 0.0, q.y - QUAY));
  wall = blend(wall, cHaze, (0.1 + 0.25 * h.y) * smoothstep(-0.2, 0.5, f));
  vec2 g = vec2(f * mix(7.0, 11.0, h.y), (q.y - QUAY) * mix(64.0, 44.0, near));
  vec2 pane = abs(fract(g) - 0.5);
  float slow = floor(t * 0.02 + hash(floor(g) + id) * 10.0);
  float lit = step(mix(0.72, 0.62, near) + 0.16 * h.x, hash(floor(g) + vec2(id * 3.0, slow)));
  float window = smoothstep(0.36, 0.28, pane.x) * smoothstep(0.32, 0.24, pane.y) * step(body, -0.006);
  vec3 lamp = hash(floor(g) + 9.0) < 0.7 ? blend(cAccent, cGlow, 0.35) : cAccent2;
  wall = mix(wall, mix(blend(cGlow, cHaze, 0.35), lamp, uDark), window * lit * mix(0.45, 0.95, near) * mix(0.6, 1.0, uDark));
  wall = blend(wall, cDeep, window * (1.0 - lit) * 0.2);
  // Warning light on the highest masts.
  float beacon = exp(-length(vec2(f / cells, q.y - QUAY - tall - 0.05)) * 330.0) * step(0.8, h.z);
  wall = shine(wall, cAccent2, beacon * (0.4 + 0.6 * smoothstep(0.2, 0.9, sin(t * 1.6 + h.x * TAU))));
  return vec4(wall, cover);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  float depth = QUAY - p.y;
  float wet = step(0.0, depth);
  vec2 q = p;
  float ripple = 0.0;
  if (wet > 0.5) {
    ripple = noise(vec2(p.x * 9.0, depth * 260.0 / (0.6 + depth * 7.0) - t * 0.5)) - 0.5;
    q = vec2(p.x + ripple * 0.022, QUAY + depth * 1.5 + ripple * depth * 0.5);
  }
  float up = q.y - QUAY;
  vec3 col = blend(blend(cHaze, cAccent2, 0.45), cBg, smoothstep(0.0, 0.72, up));
  float cluster = exp(-pow((q.x / aspect - 0.24) * 2.4, 2.0));
  col = shine(col, blend(cAccent, cAccent2, 0.4), 0.42 * exp(-up * 5.0) * (0.35 + cluster));
  // Low clouds catch the light of the city.
  float cloud = fbm4(vec2(q.x * 1.3 - t * 0.006, up * 3.4 + 3.0) + parallax(0.2));
  col = shine(col, blend(cAccent2, cAccent, 0.35), 0.2 * smoothstep(0.46, 0.8, cloud) * smoothstep(0.95, 0.2, up) * (0.4 + cluster));
  col = shine(col, mix(cAccent, vec3(1.0), uDark), stars(q, 20.0, 0.18) * smoothstep(0.4, 0.75, up) * 0.6);

  for (float i = 0.0; i < 4.0; i++) {
    vec4 row = houses(q + parallax(0.3 + i * 0.25), i, t);
    col = mix(col, row.rgb, row.a);
    col = shine(col, blend(cAccent, cAccent2, 0.5), 0.07 * exp(-up * 9.0) * (1.0 - i / 3.0));
  }
  if (wet > 0.5) {
    col = blend(col, cDeep, mix(0.3, 0.62, sat(depth * 5.0)) * mix(0.4, 1.0, uDark));
    col = blend(col, blend(cHaze, cAccent2, 0.5), 0.14 * smoothstep(0.1, 0.45, ripple));
  }
  float edge = abs(p.y - QUAY);
  col = mix(col, cDeep, smoothstep(0.006, 0.003, edge) * 0.8);
  // Lamps along the quay.
  float lx = p.x * 11.0;
  float glow = length(vec2((fract(lx) - 0.5) / 11.0, p.y - QUAY - 0.012));
  col = shine(col, blend(cAccent, cGlow, 0.5), exp(-glow * 170.0) * 1.1 + exp(-glow * 40.0) * 0.1);
  return col;
}`,
};
