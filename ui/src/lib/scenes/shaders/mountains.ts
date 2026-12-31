import type { SceneSource } from '../types';

export const mountains: SceneSource = {
  name: { de: 'Bergkette', en: 'Mountain range' },
  tags: ['nature', 'calm'],
  glsl: `
vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 sun = at(0.36, 0.67) + parallax(0.15);
  float d = length(p - sun);
  vec3 low = blend(blend(cSurface, cAccent, mix(0.4, 0.5, uDark)), cGlow, 0.12);
  vec3 col = blend(low, blend(cBg, cAccent2, 0.25), smoothstep(-0.05, 0.5, p.y));
  float veil = fbm3(vec2(p.x * 1.1 - t * 0.004, p.y * 6.5 + p.x * 0.8) + 3.0);
  col = blend(col, blend(cAccent2, cGlow, 0.4), 0.24 * smoothstep(0.5, 0.85, veil));
  col = shine(col, blend(cAccent, cGlow, 0.5), 0.55 * exp(-d * 4.6));
  col = mix(col, blend(cGlow, cAccent, 0.08 * uDark), fill(d - 0.056));

  for (float i = 0.0; i < 5.0; i++) {
    float near = i / 4.0;
    vec2 q = p + parallax(0.25 + near);
    float x = q.x * mix(2.3, 1.35, near) + pick(i + 1.0) * 60.0;
    // The second chain carries the main summit on the right.
    float summit = i == 1.0 ? 0.27 * exp(-pow((q.x / aspect - 0.2) * 5.2, 2.0)) : 0.0;
    float rise = mix(0.6, 1.25, smoothstep(0.1, 0.75, abs(q.x / aspect + 0.06)));
    float top = mix(0.0, -0.52, near) + (0.05 + 0.23 * peaks(x)) * mix(0.75, 1.15, near) * mix(1.0, rise, near) + summit;
    float below = top - q.y;
    vec3 rock = blend(blend(low, cAccent2, 0.35), cDeep, mix(0.22, 0.94, near * near * 0.5 + near * 0.5));
    // Sunlight comes from the left, so the left flanks glow.
    float lit = flank(x, below * 2.0);
    if (summit > 0.01) {
      float zigzag = (noise1(below * 26.0) - 0.5) * 0.05 + (noise1(below * 71.0) - 0.5) * 0.018;
      lit = mix(lit, step(q.x, 0.2 * aspect + zigzag * smoothstep(0.0, 0.06, below)), 0.8 * smoothstep(0.01, 0.1, summit));
    }
    float snow = smoothstep(0.26, 0.0, below) * (1.0 - near * 0.7);
    rock = blend(rock, blend(cGlow, cAccent, 0.35), lit * snow * mix(0.55, 0.6, uDark) * (i == 1.0 ? 1.0 : 0.55));
    rock = blend(rock, cDeep, (1.0 - lit) * snow * 0.25);
    // Mist gathers in the valleys and drifts along.
    float mist = smoothstep(0.02, 0.3, below + 0.16 * (noise(vec2(q.x * 2.4 + t * 0.012 * (1.0 + i), i * 7.0 + below * 5.0)) - 0.5));
    rock = blend(rock, blend(low, cHaze, near * 0.8), mist * mix(0.85, 0.3, near));
    col = mix(col, rock, fill(-below));
  }
  // A few birds in front of the light.
  for (float i = 0.0; i < 5.0; i++) {
    vec2 b = p - sun - vec2(0.13 + 0.032 * i + 0.012 * sin(i * 4.0) + 0.02 * sin(t * 0.02), 0.015 + 0.02 * sin(i * 2.3) + 0.012 * i);
    float flap = 0.35 + 0.3 * sin(t * 2.6 + i * 1.7);
    float wing = abs(b.y - abs(b.x) * flap + b.x * b.x * 40.0) - 0.0011;
    col = mix(col, cDeep, 0.75 * fill(max(wing, abs(b.x) - 0.0095)));
  }
  return col;
}`,
};
