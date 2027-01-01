import type { SceneSource } from '../types';

export const silk: SceneSource = {
  name: { de: 'Seide', en: 'Silk' },
  tags: ['abstract', 'calm'],
  glsl: `
float folds(vec2 q, float t) {
  float warp = noise(q * vec2(1.1, 0.7) + vec2(t * 0.012, -t * 0.008) + pick2(1.0) * 20.0);
  float bend = noise(q * vec2(0.8, 1.7) + 9.0 + vec2(-t * 0.01, t * 0.009));
  float x = q.x * 2.7 + warp * 3.6 + 0.55 * q.y;
  // Broad drapes with a few narrow pleats riding on them.
  return sin(x * 1.5 + t * 0.035) * 0.5 + sin(x * 3.1 + bend * 5.0 - t * 0.05) * 0.26 + sin(x * 6.4 + warp * 7.0 + bend * 4.0) * 0.09;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = rot(0.62) * (p + parallax(0.5));
  q.x *= 1.0 + 0.35 * q.y;
  const vec2 E = vec2(0.006, 0.0);
  float slow = t * 0.5;
  float h = folds(q, slow);
  vec2 g = vec2(folds(q + E, slow) - h, folds(q + E.yx, slow) - h) / E.x;
  vec3 n = normalize(vec3(-g * 0.24, 1.0));
  vec3 l = normalize(vec3(-0.62, 0.35, 0.62));
  float lambert = dot(n, l);
  // Threads run along the folds, so the shine stretches across them.
  float along = dot(n.xz, normalize(vec2(-0.32, 1.0)));
  float sheen = pow(sat(along), 26.0);
  float soft = pow(sat(along), 5.0);

  vec3 base = blend(cAccent, cAccent2, smoothstep(-0.75, 0.75, p.x * 0.55 - p.y * 0.7 + h * 0.25));
  vec3 shadow = blend(base, cDeep, mix(0.62, 0.86, uDark));
  vec3 col = blend(shadow, base, smoothstep(-0.25, 0.95, lambert) * mix(0.95, 0.72, uDark));
  col = blend(col, blend(base, cGlow, 0.6), soft * mix(0.5, 0.26, uDark));
  col = shine(col, blend(cGlow, base, 0.2), sheen * mix(0.7, 0.5, uDark));
  // Light bounced from the neighbouring fold keeps the shadows alive.
  col = shine(col, blend(cAccent2, cAccent, 0.5), 0.1 * sat(-n.x) * sat(1.0 - lambert));
  // The left side stays quiet.
  col = blend(col, mix(cBg, cDeep, uDark), mix(0.3, 0.55, uDark) * smoothstep(0.62, -0.05, uv.x + uv.y * 0.18));
  float thread = noise(vec2(q.x * 420.0, q.y * 26.0)) - 0.5;
  return col * (1.0 + thread * 0.045 * soft);
}`,
};
