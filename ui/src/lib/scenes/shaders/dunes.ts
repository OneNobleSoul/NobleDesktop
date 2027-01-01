import type { SceneSource } from '../types';

export const dunes: SceneSource = {
  name: { de: 'Dünen', en: 'Dunes' },
  tags: ['nature', 'calm', 'light'],
  glsl: `
// Asymmetric wave: long climb, short slip face. x: height, y: position in the wave.
vec2 dune(float x) {
  float w = fract(x);
  float h = w < 0.68 ? w / 0.68 : (1.0 - w) / 0.32;
  h = h * h * (3.0 - 2.0 * h);
  return vec2(h, w);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 sun = at(0.7, 0.75) + parallax(0.2);
  float d = length(p - sun);
  vec3 low = blend(cSurface, cAccent, mix(0.42, 0.3, uDark));
  vec3 col = blend(low, blend(cBg, cAccent2, 0.22), smoothstep(0.42, 1.0, uv.y));
  col = shine(col, blend(cAccent, cGlow, 0.4), 0.38 * exp(-d * 4.2));
  col = mix(col, blend(cGlow, cAccent, 0.12), fill(d - 0.075));
  float cirrus = fbm3(vec2(p.x * 1.6 + t * 0.004, p.y * 9.0 + p.x * 1.2));
  col = blend(col, cGlow, 0.2 * smoothstep(0.52, 0.8, cirrus) * smoothstep(0.55, 0.8, uv.y));

  vec3 lit = blend(cAccent, cGlow, mix(0.42, 0.22, uDark));
  vec3 shade = blend(blend(cAccent, cAccent2, 0.45), cDeep, mix(0.42, 0.72, uDark));
  for (float i = 0.0; i < 5.0; i++) {
    float near = i / 4.0;
    vec2 q = p + parallax(0.3 + near * 0.9);
    float size = mix(2.6, 0.62, sqrt(near));
    float x = q.x * size + pick(i + 1.0) * 7.0 + 0.16 * sin(q.x * 3.1 + i);
    float tall = mix(0.05, 0.2, near) * (0.55 + 0.9 * noise1(x * 0.6 + i * 9.0));
    float top = mix(0.02, -0.52, near) + tall * dune(x).x + 0.012 * sin(q.x * 5.0 + i * 2.0);
    float below = top - q.y;
    if (below < -px) continue;
    // The crest line runs down the dune in an S and separates the lit from the shaded side.
    float s = x + (below * 1.15 + 0.05 * sin(below * 17.0 + i)) * size * 0.9;
    float side = dune(s).y;
    float face = smoothstep(0.67, 0.69 + px * 3.0, side) * smoothstep(1.0, 0.86, side);
    float slope = smoothstep(0.0, 0.68, side) * step(side, 0.68);
    float ripples = sin((below * 1.9 + s * 0.16) * mix(420.0, 150.0, near) + 5.0 * noise(vec2(s * 5.0, below * 20.0)));
    float light = max(face, 0.2 + 0.34 * slope * slope) + ripples * 0.055 * near * smoothstep(0.02, 0.2, below);
    // Wind carries sand along the ground in faint veils.
    light += 0.12 * near * smoothstep(0.6, 0.85, noise(vec2(q.x * 2.0 - t * 0.05, below * 13.0 + i)));
    vec3 body = blend(shade, lit, sat(light));
    body = blend(body, low, (1.0 - near) * 0.62 + 0.25 * smoothstep(0.1, 0.4, below) * (1.0 - near));
    body = blend(body, shade, 0.5 * near * smoothstep(0.1, 0.55, below));
    col = mix(col, body, fill(-below));
  }
  return col;
}`,
};
