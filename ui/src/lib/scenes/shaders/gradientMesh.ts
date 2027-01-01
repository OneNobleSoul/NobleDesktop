import type { SceneSource } from '../types';

export const gradientMesh: SceneSource = {
  name: { de: 'Farbverlauf', en: 'Colour gradient' },
  tags: ['abstract', 'calm', 'light'],
  glsl: `
// Edge of one sheet: a long wave whose shape changes over minutes.
float sheet(float x, float i, float t) {
  float a = pick(i + 1.0) * TAU, b = pick(i + 11.0) * TAU;
  return 0.17 * sin(x * (1.25 + 0.12 * i) + a + t * 0.021) + 0.075 * sin(x * (2.5 - 0.1 * i) + b - t * 0.029) + 0.02 * sin(x * 4.3 + a * 2.0 + t * 0.037);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec3 tones[6];
  tones[0] = blend(cAccent2, cBg, 0.55);
  tones[1] = blend(cAccent2, cAccent, 0.22);
  tones[2] = blend(cAccent, cAccent2, 0.45);
  tones[3] = cAccent;
  tones[4] = blend(cAccent, cGlow, 0.42);
  tones[5] = blend(cAccent2, cGlow, 0.3);

  vec3 col = blend(cBg, cHaze, 0.75 * smoothstep(-0.7, 0.6, p.x * 0.6 + p.y));
  col = blend(col, blend(cAccent2, cBg, 0.35), 0.35 * exp(-length(p - at(0.85, 0.95)) * 1.8));
  // Sheets of tinted glass that rise to the right, stacked from back to front.
  vec2 r = rot(-0.5) * p;
  for (float i = 0.0; i < 6.0; i++) {
    vec2 q = r + parallax(0.3 + i * 0.16);
    float edge = 0.29 - i * 0.125 + sheet(q.x, i, t) * (1.0 - 0.07 * i);
    // The slope turns the vertical distance into the real one, so all edges are equally sharp.
    float slope = sheet(q.x + 0.01, i, t) - sheet(q.x - 0.01, i, t);
    float d = (edge - q.y) / sqrt(1.0 + slope * slope * 2500.0);
    float cover = smoothstep(-px, px, d);
    col = blend(col, cDeep, mix(0.16, 0.42, uDark) * exp(-max(-d, 0.0) * 15.0) * (1.0 - cover));
    if (cover <= 0.0) continue;
    vec3 tone = tones[int(i)];
    float across = 0.5 + 0.5 * sin(q.x * 1.7 + i * 1.3 + t * 0.017);
    tone = blend(tone, tones[int(mod(i + 2.0, 6.0))], 0.42 * across);
    // Dense at the edge, clear further in, where the sheet lets the ones behind it through.
    float body = mix(0.97, 0.42, smoothstep(0.0, 0.5, d));
    vec3 inner = blend(tone, mix(blend(cBg, tone, 0.35), blend(cDeep, tone, 0.28), uDark), smoothstep(0.03, 0.62, d) * 0.85);
    inner = blend(inner, cGlow, 0.32 * exp(-d * 13.0) + 0.5 * smoothstep(0.0042, 0.0, abs(d - 0.0022)));
    col = blend(col, inner, cover * body);
  }
  // A breath of paper grain keeps the large areas alive.
  float grain = hash(floor(p * 900.0)) - 0.5;
  return col * (1.0 + grain * 0.035);
}`,
};
