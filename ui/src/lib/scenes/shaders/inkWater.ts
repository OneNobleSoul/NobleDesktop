import type { SceneSource } from '../types';

export const inkWater: SceneSource = {
  name: { de: 'Tinte im Wasser', en: 'Ink in water' },
  tags: ['abstract', 'calm'],
  glsl: `
// Falling ink. q is relative to the point where it enters, x of the result is the density.
vec2 plume(vec2 q, float reach, float t, float seed) {
  float down = max(-q.y, 0.0);
  float sway = 0.09 * sin(down * 3.1 + seed + t * 0.02) * down;
  vec2 v = vec2(q.x - sway, q.y);
  vec2 flow = v * 2.1 + vec2(seed * 7.0, t * 0.035);
  float a = fbm3(flow);
  float b = fbm3(flow * 1.5 + vec2(a * 2.8, -a * 2.2) + 5.0 + t * 0.008);
  float c = fbm3(flow * 3.0 + vec2(b, a) * 3.6);
  // The cloud is a thin thread at the top and rolls out at its head.
  float wide = 0.018 + 0.33 * pow(sat(down / reach), 1.5);
  float edge = abs(v.x + (b - 0.5) * 0.55 * sat(down * 2.0)) / wide;
  float head = smoothstep(reach * 1.12, reach * 0.62, down + (a - 0.5) * 0.7);
  float body = smoothstep(1.15, 0.1, edge) * head;
  float curls = smoothstep(0.2, 0.75, c * 0.6 + b * 0.4);
  return vec2(body * mix(0.5, 1.35, curls), c * 0.65 + b * 0.35);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.5);
  vec3 light = mix(vec3(1.0), blend(cHaze, cAccent, 0.3), uDark);
  vec3 col = blend(blend(cBg, cDeep, 0.35 * uDark), light, mix(0.55, 0.62, uDark) * exp(-length(p - at(0.36, 0.75)) * 1.7));

  vec2 second = plume(q - at(0.84, 1.03), 0.88, t, 3.0);
  vec2 first = plume(q - at(0.6, 1.03), 1.12, t, 1.0);
  vec3 inkB = cAccent2, inkA = cAccent;
  // Dense parts swallow light on pale water and glow in dark water.
  vec3 thickA = mix(blend(inkA, cDeep, 0.55), blend(inkA, cGlow, 0.35), uDark);
  vec3 thickB = mix(blend(inkB, cDeep, 0.5), blend(inkB, cGlow, 0.2), uDark);
  float fold2 = smoothstep(0.35, 0.68, second.y), fold1 = smoothstep(0.35, 0.68, first.y);
  col = blend(col, blend(blend(inkB, cDeep, 0.6 * uDark), thickB, fold2), sat(second.x * 0.82));
  col = blend(col, cDeep, 0.22 * sat(first.x));
  col = blend(col, blend(blend(inkA, mix(cHaze, cDeep, uDark), 0.5), thickA, fold1), sat(first.x * 0.95));
  // Where both inks meet they mix.
  col = blend(col, blend(thickA, thickB, 0.5), 0.4 * sat(first.x) * sat(second.x));
  col = shine(col, cGlow, 0.24 * uDark * sat(first.x) * smoothstep(0.62, 0.86, first.y));

  // Fine specks sink around the cloud.
  vec2 g = q * 24.0 + vec2(0.4 * sin(t * 0.1 + q.y * 3.0), t * 0.07);
  vec3 h = hash3(floor(g));
  float speck = smoothstep(0.06, 0.02, length(fract(g) - 0.2 - 0.6 * h.xy)) * step(0.8, h.z);
  return blend(col, h.x < 0.6 ? inkA : inkB, speck * 0.45 * smoothstep(0.7, 0.2, abs(q.x - at(0.68, 0.0).x)));
}`,
};
