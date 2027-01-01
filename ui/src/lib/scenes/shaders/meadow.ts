import type { SceneSource } from '../types';

export const meadow: SceneSource = {
  name: { de: 'Sommerwiese', en: 'Summer meadow' },
  tags: ['nature', 'cozy', 'light'],
  glsl: `
// Grass of one row. Returns coverage and height along the blade.
vec2 blades(vec2 q, float cells, float tall, float row, float soft, float t) {
  float x = q.x * cells + row * 17.3;
  float id = floor(x);
  vec2 best = vec2(0.0);
  // Wind runs through the grass as a wave.
  float wind = sin(t * 0.55 - x / cells * 2.6 + row) * 0.5 + 0.5 * noise1(t * 0.4 + x * 0.13);
  for (float k = -2.0; k <= 2.0; k++) {
    vec3 h = hash3(vec2(id + k, row));
    float size = tall * mix(0.45, 1.0, h.x);
    float s = q.y / size;
    if (s > 1.0) continue;
    s = max(s, 0.0);
    float bend = ((h.y - 0.5) * 0.75 + wind * 0.3) * size * s * s;
    float width = (0.17 + 0.16 * h.z) / cells * (1.0 - s * s);
    float d = abs((x - id - k - h.z) / cells - bend) - width;
    float cover = smoothstep(soft, -soft, d);
    if (cover > best.x) best = vec2(cover, s);
  }
  return best;
}

// Poppies and daisies on thin stems. rgb and coverage.
vec4 flowers(vec2 q, float cells, float tall, float row, float soft, float t) {
  float x = q.x * cells + row * 9.7;
  float id = floor(x);
  vec4 sum = vec4(0.0);
  for (float k = -1.0; k <= 1.0; k++) {
    vec3 h = hash3(vec2(id + k + 40.0, row * 3.0));
    if (h.z < 0.38) continue;
    float size = tall * mix(0.75, 1.2, h.x);
    float base = (id + k + 0.2 + 0.6 * h.y - row * 9.7) / cells;
    float wind = sin(t * 0.55 - base * 2.6 + row + 0.4) * 0.5 + 0.5 * noise1(t * 0.4 + (id + k) * 0.7);
    float lean = ((h.y - 0.5) * 0.25 + wind * 0.13) * size;
    float s = sat(q.y / size);
    float stem = abs(q.x - base - lean * s * s) - 0.0011 - soft * 0.3;
    float onStem = smoothstep(soft + 0.0004, -soft, stem) * step(q.y, size) * step(0.0, q.y);
    sum = mix(sum, vec4(blend(cLeaf, mix(cLeaf * 0.1, cDeep, uDark), 0.72), 1.0), onStem);
    vec2 o = q - vec2(base + lean, size);
    float r = tall * mix(0.085, 0.13, h.x);
    if (dot(o, o) > r * r * 1.6) continue;
    o = rot(-lean * 4.0) * o / r;
    bool poppy = h.z < 0.76;
    float a = atan(o.y, o.x);
    vec3 tone;
    float d;
    if (poppy) {
      // Seen from the side: an open bowl with a wavy rim that lets the light through.
      float rim = 0.42 + 0.1 * sin(o.x * 7.0 + h.x * 9.0) + 0.1 * abs(o.x);
      d = max(length(o * vec2(0.92, 1.12)) - 1.0, o.y - rim);
      tone = blend(blend(cPetal, cDeep, 0.22), blend(cPetal, cGlow, 0.45), smoothstep(-0.9, 0.55, o.y + 0.25 * sin(o.x * 9.0 + h.y * 5.0)));
      tone = blend(tone, cDeep, 0.3 * smoothstep(0.12, 0.0, abs(o.x - 0.12 * o.y)));
    } else {
      o.y *= 1.7;
      float l = length(o);
      d = l - 0.62 - 0.42 * abs(cos(a * 5.0 + h.x * 3.0));
      tone = blend(mix(vec3(1.0), cGlow, 0.35), cPetal, 0.25 * smoothstep(0.7, 0.2, l));
      tone = mix(tone, blend(cPetal, cDeep, 0.1), smoothstep(0.34, 0.28, l));
    }
    float cover = smoothstep(soft / r + px / r, -soft / r, d * 0.7);
    sum = mix(sum, vec4(tone, 1.0), cover);
  }
  return sum;
}

// Everything behind the grass.
vec3 backdrop(vec2 p, vec2 sun, float d, vec3 warm, vec3 low, float t) {
  vec3 col = blend(low, blend(cBg, cLeaf, mix(0.3, 0.2, uDark)), smoothstep(-0.1, 0.55, p.y));
  col = shine(col, warm, 0.72 * exp(-d * 3.6));
  col = blend(col, cGlow, 0.9 * smoothstep(0.075, 0.035, d));

  // Blurred trees and hills on the horizon.
  float wood = -0.05 + 0.13 * ridge((p.x + parallax(0.3).x) * 2.7 + pick(1.0) * 20.0) * smoothstep(0.0, 0.7, abs(p.x - sun.x));
  col = blend(col, blend(blend(cLeaf, cDeep, 0.45), low, 0.42), 0.85 * smoothstep(0.022, -0.022, p.y - wood));
  float land = -0.075 + 0.02 * sin(p.x * 2.1 + 1.0);
  col = blend(col, blend(blend(cLeaf, cDeep, 0.3), warm, 0.3 + 0.35 * exp(-d * 2.2)), smoothstep(0.02, -0.02, p.y - land));

  // Discs of light in the haze over the field.
  for (float i = 0.0; i < 2.0; i++) {
    vec2 g = (p + parallax(0.6 + i * 0.4)) * (5.0 + i * 3.0) + vec2(t * 0.02, sin(t * 0.07 + i) * 0.3);
    vec3 h = hash3(floor(g) + i * 60.0);
    float r = 0.07 + 0.13 * h.x;
    float disc = smoothstep(r, r * 0.7, length(fract(g) - 0.25 - h.xy * 0.5)) * step(0.55, h.z);
    col = shine(col, warm, disc * 0.2 * smoothstep(0.32, -0.05, abs(p.y + 0.06)) * (0.7 + 0.3 * sin(t * 0.6 + h.y * TAU)));
  }
  return col;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 sun = at(0.66, 0.66) + parallax(0.1);
  float d = length(p - sun);
  float glow = exp(-d * 1.3);
  vec3 warm = blend(cPetal, cGlow, 0.55);
  vec3 dusk = mix(cLeaf * 0.16, cDeep, uDark);
  vec3 low = blend(blend(cSurface, cPetal, 0.3), cGlow, mix(0.2, 0.05, uDark));

  // From the nearest row to the farthest, so hidden rows cost nothing. Sums up roots like blend().
  vec3 sum = vec3(0.0);
  float open = 1.0;
  for (float i = 4.0; i >= 0.0 && open > 0.015; i--) {
    float near = i / 4.0;
    vec2 q = p + parallax(0.5 + near);
    q.y -= mix(-0.15, -0.58, near) + 0.012 * sin(q.x * 3.0 + i * 2.0);
    float tall = mix(0.085, 0.4, near * near * 0.4 + near * 0.6);
    if (q.y > tall * 1.4) continue;
    // The third row is in focus.
    float soft = px * 0.8 + 0.0042 * abs(near - 0.5) * (near > 0.5 ? 1.6 : 1.0);
    if (q.y > -0.05 * tall) {
      vec4 bloom = flowers(q, mix(19.0, 3.1, pow(near, 0.75)), tall * 1.02, i, soft, t);
      float k = bloom.a * mix(1.0, 0.9, near);
      sum += sqrt(blend(bloom.rgb, low, 0.32 * (1.0 - near))) * k * open;
      open *= 1.0 - k;
    }
    vec2 grass = blades(q, mix(95.0, 17.0, pow(near, 0.7)), tall, i + 1.0, soft, t);
    vec3 green = blend(blend(cLeaf, dusk, mix(0.3, 0.88, near)), warm, grass.y * grass.y * mix(0.62, 0.32, near) * (0.35 + 0.65 * glow));
    sum += sqrt(green) * grass.x * open;
    open *= 1.0 - grass.x;
    float soil = smoothstep(tall * 0.6, -tall * 0.05, q.y) * 0.9;
    sum += sqrt(blend(blend(cLeaf, dusk, mix(0.36, 0.95, near)), warm, 0.14 * (1.0 - near))) * soil * open;
    open *= 1.0 - soil;
  }
  if (open > 0.015) sum += sqrt(backdrop(p, sun, d, warm, low, t)) * open;
  return shine(sum * sum, warm, 0.1 * exp(-d * 1.6));
}`,
};
