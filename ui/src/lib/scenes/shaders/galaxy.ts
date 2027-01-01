import type { SceneSource } from '../types';

export const galaxy: SceneSource = {
  name: { de: 'Spiralgalaxie', en: 'Spiral galaxy' },
  tags: ['space', 'dark'],
  glsl: `
vec3 scene(vec2 uv, vec2 p, float t) {
  vec3 ink = mix(blend(cAccent2, cText, 0.35), vec3(1.0), uDark);
  vec3 col = blend(cBg, cDeep, 0.45 * uDark * smoothstep(0.2, 1.0, length(p * vec2(0.8, 1.0))));
  float veil = fbm3(p * 1.7 + pick2(3.0) * 20.0);
  col = blend(col, cHaze, 0.55 * smoothstep(0.35, 0.8, veil));
  col = shine(col, ink, stars(p + parallax(0.2), 17.0, 0.4) * 0.75 + stars(p * rot(0.7) + parallax(0.35), 33.0, 0.35) * 0.45);

  // The disc is seen at an angle and turns as a whole.
  vec2 q = rot(-0.42) * (p - at(0.64, 0.53) + parallax(0.7));
  float thick = q.y;
  q.y *= 2.55;
  float r = length(q);
  mat2 spin = rot(t * 0.0045);
  vec2 s = spin * q;
  float a = atan(s.y, s.x);
  float wind = a * 2.0 + 7.2 * log(r + 0.035);
  float rough = fbm4(s * 7.0 + pick2(4.0) * 30.0);
  float arm = 0.5 + 0.5 * cos(wind + (rough - 0.5) * 2.6);
  float disc = exp(-r * 3.3) * smoothstep(1.05, 0.3, r) * mix(1.6, 1.0, uDark);
  float dust = smoothstep(0.52, 0.95, 0.5 + 0.5 * cos(wind + 1.15 + (rough - 0.5) * 3.4)) * smoothstep(0.05, 0.2, r);
  float gas = arm * arm * (0.3 + rough * rough * 2.4);
  vec3 tint = blend(blend(cAccent, cGlow, 0.35), cAccent2, smoothstep(0.08, 0.5, r));
  col = shine(col, tint, disc * (0.3 + 2.1 * gas));
  col = blend(col, mix(blend(cBg, cText, 0.1), cDeep, uDark), dust * disc * 1.5 * mix(0.35, 1.0, uDark));
  // Star clusters and glowing regions follow the arms.
  float knots = noise(s * 34.0) * rough;
  knots = smoothstep(0.34, 0.62, knots) * arm * arm * smoothstep(0.06, 0.2, r);
  col = shine(col, blend(cAccent, cGlow, 0.2), knots * disc * 2.6);
  vec2 g = s * 80.0;
  vec3 h = hash3(floor(g));
  // The cells lie flat in the disc, but every star stays a round point.
  vec2 o = (fract(g) - 0.25 - 0.5 * h.xy) / 80.0 * spin;
  float mag = sat((h.z - 0.55) / 0.45);
  mag *= mag * mag;
  float size = mix(0.0006, 0.0017, mag), dot1 = max(size, 0.6 * px);
  float grain = smoothstep(dot1 * 1.6, dot1 * 0.2, length(vec2(o.x, o.y / 2.55))) * step(0.55, h.z) * size / dot1;
  col = shine(col, ink, grain * (0.4 + mag) * disc * (0.35 + arm) * 2.2);
  float core = exp(-length(vec2(q.x, thick * 1.75)) * 15.0);
  col = shine(col, blend(cGlow, cAccent, 0.25), core * 1.7 + exp(-r * 6.5) * 0.34);
  return col;
}`,
};
