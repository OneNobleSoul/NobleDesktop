import type { SceneSource } from '../types';

export const aurora: SceneSource = {
  name: { de: 'Polarlicht', en: 'Northern lights' },
  tags: ['nature', 'calm', 'dark'],
  glsl: `
const float SHORE = -0.27;

// One curtain. x: brightness, y: height above its lower edge.
vec2 curtain(vec2 q, float i, float t) {
  float x = q.x * (1.0 - i * 0.12) + i * 2.7 + pick(i) * 9.0;
  // The veil leans and curls a little on its way up.
  x += 0.028 * sin(q.y * 6.0 + t * 0.03 + i * 2.0) + (0.12 + 0.1 * q.x) * q.y;
  float fold = noise(vec2(x * 1.4, t * 0.021 + i * 5.0));
  float edge = -0.05 + i * 0.14 + 0.13 * sin(x * 1.5 + t * 0.017) + 0.16 * (fold - 0.5);
  float h = q.y - edge - q.x * 0.16;
  float s = x * 7.0 + fold * 9.0;
  float rays = noise(vec2(s, t * 0.05 + i * 3.0)) * 0.6 + noise(vec2(s * 3.3, t * 0.09)) * 0.4;
  float body = smoothstep(-0.012, 0.035, h) * exp(-max(h, 0.0) * mix(9.0, 2.8, rays));
  float patches = smoothstep(0.18, 0.75, noise(vec2(x * 0.9 - t * 0.008, i * 4.0 + 2.0)));
  return vec2(body * (0.25 + rays) * patches, h);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  // The lake mirrors everything above the shore.
  float water = step(p.y, SHORE);
  vec2 q = p;
  float depth = SHORE - p.y;
  float ripple = 0.0;
  if (water > 0.5) {
    ripple = noise(vec2(p.x * 14.0, depth * 190.0 / (0.25 + depth * 5.0) - t * 0.35)) - 0.5;
    q = vec2(p.x + ripple * 0.012, SHORE + depth * 1.05 + ripple * (0.012 + depth * 0.14));
  }
  float up = q.y + 0.5;
  vec3 col = blend(blend(cHaze, cAccent2, 0.12), cBg, smoothstep(0.15, 0.95, up));
  col = blend(col, cSurface, 0.6 * (1.0 - uDark) * smoothstep(1.0, 0.3, up));
  vec2 far = q + parallax(0.3);
  col = shine(col, mix(cAccent, vec3(1.0), uDark), stars(far, 26.0, 0.32) * smoothstep(0.2, 0.5, up) * mix(0.5, 0.9, uDark));

  for (float i = 2.0; i >= 0.0; i--) {
    vec2 c = curtain(q + parallax(0.5 + i * 0.1), i, t);
    vec3 tint = blend(cAccent, cAccent2, smoothstep(0.02, 0.42, c.y + i * 0.07));
    tint = blend(tint, cGlow, 0.45 * smoothstep(0.05, 0.0, c.y) * uDark);
    col = shine(col, tint, c.x * (1.05 - i * 0.22));
  }

  // Two mountain chains, the near one rises to the right.
  vec2 m = q + parallax(1.0);
  float x = m.x + pick(5.0) * 40.0;
  float farRidge = SHORE + 0.02 + 0.17 * peaks(x * 2.3) * smoothstep(1.3, -0.4, m.x);
  float nearRidge = SHORE - 0.02 + 0.36 * peaks(x * 1.9 + 9.0) * smoothstep(-0.35, 0.8, m.x) + 0.02 * ridge(x * 7.0);
  vec3 snow = blend(cHaze, cAccent, 0.42);
  float light = flank(x * 2.3, (farRidge - m.y) * 2.3) * 0.36;
  col = mix(col, blend(blend(cHaze, cDeep, 0.5), snow, light), fill(m.y - farRidge));
  light = flank(x * 1.9 + 9.0, (nearRidge - m.y) * 1.9) * smoothstep(0.24, 0.0, nearRidge - m.y);
  col = mix(col, blend(cDeep, snow, light * 0.62), fill(m.y - nearRidge));

  if (water > 0.5) {
    col = blend(col, cDeep, mix(0.12, 0.42, sat(depth * 4.0)) * mix(0.55, 1.0, uDark));
    col += blend(cHaze, cAccent, 0.5) * smoothstep(0.32, 0.5, ripple) * 0.1 * smoothstep(0.0, 0.05, depth);
  }
  col = blend(col, blend(cHaze, cAccent, 0.5), 0.35 * exp(-abs(p.y - SHORE) * 55.0));
  return col;
}`,
};
