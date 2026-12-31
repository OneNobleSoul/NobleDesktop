import type { SceneSource } from '../types';

export const sakuraHill: SceneSource = {
  name: { de: 'Kirschbaumhügel', en: 'Cherry tree hill' },
  tags: ['nature', 'cozy', 'light'],
  glsl: `
float limb(vec2 q, vec2 a, vec2 b, float wa, float wb) {
  vec2 e = b - a;
  float k = sat(dot(q - a, e) / dot(e, e));
  return length(q - a - e * k) - mix(wa, wb, k);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 sun = at(0.52, 0.62) + parallax(0.15);
  float d = length(p - sun);
  vec3 low = blend(cSurface, cPetal, mix(0.22, 0.34, uDark));
  vec3 col = blend(low, blend(cBg, cLeaf, mix(0.28, 0.2, uDark)), smoothstep(-0.15, 0.5, p.y));
  col = shine(col, cPetal, 0.2 * exp(-d * 3.4));
  col = mix(col, blend(cGlow, cPetal, 0.16), fill(d - 0.17) * mix(0.75, 0.92, uDark));

  // Far mountain with a snow cap, the light side faces the sun.
  vec2 m = p - at(0.27, 0.0) + parallax(0.3);
  float cone = -0.17 + 0.42 * exp(-abs(m.x) * 2.6) - 0.02 * smoothstep(0.035, 0.0, abs(m.x));
  float cap = 0.1 + 0.022 * sin(m.x * 95.0) + 0.018 * sin(m.x * 41.0);
  float py = p.y + parallax(0.3).y;
  vec3 stone = blend(blend(low, cLeaf, 0.5), cDeep, 0.2 + 0.1 * step(m.x, 0.0));
  stone = blend(stone, low, 0.6 * smoothstep(0.06, -0.12, py));
  stone = blend(stone, cGlow, 0.72 * smoothstep(cap - 0.004, cap + 0.004, py) * (m.x > 0.0 ? 1.0 : 0.72));
  col = mix(col, stone, fill(py - cone));
  for (float i = 0.0; i < 2.0; i++) {
    float h = -0.13 - i * 0.07 + 0.06 * ridge(p.x * (2.6 - i) + pick(i) * 20.0 + i * 4.0);
    vec3 hill = blend(low, blend(cLeaf, mix(cLeaf * 0.3, cDeep, uDark), 0.45), 0.42 + 0.26 * i);
    col = mix(col, blend(hill, low, 0.6 * smoothstep(0.02, 0.13, h - p.y)), fill(p.y - h));
  }

  // The near hill with grass that bends in the wind.
  vec2 q = p + parallax(0.8);
  float x = q.x - (0.68 - 0.5) * aspect;
  float top = -0.225 - 0.3 * x * x + 0.018 * sin(q.x * 3.0);
  float wind = noise(vec2(q.x * 2.2 - t * 0.16, 2.0));
  float blade = noise1(q.x * 210.0 + (q.y - top) * 60.0 * (wind - 0.3)) * 0.02 * (0.4 + noise1(q.x * 24.0));
  float below = top + blade - q.y;
  vec3 dusk = mix(cLeaf * 0.2, blend(cDeep, cLeaf, 0.12), uDark);
  vec3 grass = blend(blend(cLeaf, dusk, 0.35), dusk, smoothstep(0.0, 0.32, below));
  grass = blend(grass, blend(cLeaf, cGlow, 0.35), 0.4 * exp(-max(below, 0.0) * 26.0) * (0.35 + wind));

  // The tree. Trunk first, then clouds of blossom from back to front. The grass covers its foot.
  vec2 w = vec2(x, q.y + 0.235);
  w.x -= 0.006 * sin(t * 0.4) * w.y * 4.0;
  float trunk = limb(w, vec2(0.0, -0.03), vec2(-0.025, 0.16), 0.03, 0.017);
  trunk = smin(trunk, limb(w, vec2(-0.025, 0.15), vec2(-0.15, 0.3), 0.015, 0.006), 0.03);
  trunk = smin(trunk, limb(w, vec2(-0.02, 0.13), vec2(0.12, 0.29), 0.014, 0.006), 0.03);
  trunk = smin(trunk, limb(w, vec2(-0.028, 0.16), vec2(0.01, 0.37), 0.012, 0.005), 0.02);
  float rough = (noise(w * 26.0 + t * 0.03) - 0.5) * 0.03 + (noise(w * 75.0) - 0.5) * 0.016;
  vec3 bark = blend(cDeep, cLeaf, 0.1);
  for (float i = 0.0; i < 15.0; i++) {
    if (i == 7.0) col = mix(col, bark, fill(trunk + rough * 0.15));
    float a = i * 2.4 + 0.6;
    vec2 c = vec2(cos(a) * 0.21, sin(a) * 0.085) * sqrt((i + 0.6) / 15.0) * 1.12 + vec2(-0.015, 0.345);
    c.y -= 0.35 * c.x * c.x;
    float r = 0.07 + 0.032 * hash1(i * 3.7 + 1.0);
    vec2 o = w - c;
    float puff = length(o) - r + rough;
    float light = sat(0.42 + dot(o / r, vec2(-0.42, 0.6)) + rough * 9.0);
    vec3 bloom = blend(blend(cPetal, cDeep, 0.12), cDeep, 0.3 * (1.0 - i / 15.0));
    bloom = blend(bloom, blend(cPetal, cGlow, 0.62), light);
    col = mix(col, bloom, smoothstep(0.002, -0.004, puff));
  }

  col = mix(col, grass, fill(-below));

  // Petals drift down to the left.
  for (float i = 0.0; i < 2.0; i++) {
    float size = 7.0 + i * 5.0;
    vec2 g = (p + parallax(1.0 - i * 0.3)) * size + vec2(t * 0.22, t * 0.16) * (1.0 - i * 0.25);
    g.x += 0.25 * sin(g.y * 1.3 + t * 0.2);
    vec3 h = hash3(floor(g) + i * 40.0);
    vec2 o = (fract(g) - 0.5 - (h.xy - 0.5) * 0.6) * rot(h.z * TAU + t * (h.x - 0.5));
    o.y *= 2.0 + sin(t * 0.8 + h.y * TAU);
    float petal = smoothstep(0.06, 0.045, length(o) + abs(o.x) * 0.25) * step(0.62, h.z);
    col = mix(col, blend(cPetal, cGlow, 0.5 + 0.3 * h.x), petal * 0.92);
  }
  return col;
}`,
};
