import type { SceneSource } from '../types';

export const nebula: SceneSource = {
  name: { de: 'Sternennebel', en: 'Nebula' },
  tags: ['space', 'dark'],
  glsl: `
// One dust pillar, negative inside. foot and head give its axis.
float pillar(vec2 q, vec2 foot, vec2 head, float width) {
  vec2 e = head - foot;
  float k = sat(dot(q - foot, e) / dot(e, e));
  float bend = 0.035 * sin(k * 5.0 + foot.x * 9.0);
  return length(q - foot - e * k - vec2(bend, 0.0)) - width * mix(1.5, 0.55, k);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.4);
  vec2 lamp = at(0.55, 0.74) + parallax(0.25);
  vec2 drift = pick2(1.0) * 20.0 + vec2(t * 0.003, -t * 0.002);
  float a = fbm3(q * 1.5 + drift);
  float b = fbm3(q * 1.9 + drift.yx + a * 2.4 + 7.0);
  float c = fbm3(q * 4.6 + b * 2.6 + drift);
  float d = length(q - lamp);

  float gas = smoothstep(0.28, 0.85, b * 0.7 + c * 0.3 + 0.24 * exp(-d * 1.9));
  vec3 col = blend(blend(cBg, cDeep, 0.5 * uDark), cHaze, 0.7 * a);
  vec3 tint = blend(cAccent2, cAccent, smoothstep(0.38, 0.66, a + 0.2 * (c - 0.5) - 0.12 * (d - 0.5)));
  col = shine(col, tint, gas * gas * mix(0.95, 0.72, uDark) * exp(-d * mix(0.7, 1.0, uDark)) * 1.25);
  col = shine(col, blend(tint, cGlow, 0.5), 0.55 * smoothstep(0.5, 0.86, c * 0.6 + gas * 0.4) * exp(-d * 2.4));
  vec3 ink = mix(blend(cAccent, cText, 0.4), vec3(1.0), uDark);
  col = shine(col, ink, stars(p + parallax(0.15), 18.0, 0.36) + 0.5 * stars(p * rot(1.1) + parallax(0.2), 34.0, 0.3));

  // Dark pillars stand in front of the light and are eaten away from its side.
  vec2 m = p + parallax(0.9);
  m += (vec2(b, a) - 0.5) * 0.13 + (c - 0.5) * vec2(0.075, 0.05);
  float dust = pillar(m, at(0.79, -0.12), at(0.7, 0.62), 0.085);
  dust = smin(dust, pillar(m, at(0.96, -0.15), at(0.885, 0.42), 0.1), 0.09);
  dust = smin(dust, pillar(m, at(0.6, -0.2), at(0.615, 0.27), 0.055), 0.07);
  dust = smin(dust, m.y + 0.47 - 0.14 * (a - 0.4), 0.16);
  float body = smoothstep(0.012, -0.03, dust);
  vec3 inside = blend(cDeep, blend(cAccent2, cHaze, 0.4), mix(0.2, 0.12, uDark) + 0.42 * smoothstep(0.42, 0.75, c) * smoothstep(-0.16, 0.0, dust));
  col = blend(col, inside, body * 0.96);
  float toward = sat(0.65 - 0.9 * d + 0.35);
  col = shine(col, blend(cAccent, cGlow, 0.35), exp(-abs(dust + 0.004) * 60.0) * toward * (0.2 + 0.7 * smoothstep(0.35, 0.65, c)) + exp(-abs(dust) * 16.0) * toward * 0.14);

  // The young star that lights the cloud, with the spikes of a telescope mirror.
  vec2 s = abs(p - lamp);
  float spike = exp(-s.x * 13.0 - s.y * 420.0) + exp(-s.y * 13.0 - s.x * 420.0);
  return shine(col, cGlow, exp(-d * 150.0) * 2.4 + exp(-d * 26.0) * 0.55 + spike * 0.8 + exp(-d * 5.0) * 0.12);
}`,
};
