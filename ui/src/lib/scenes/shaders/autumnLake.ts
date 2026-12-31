import type { SceneSource } from '../types';

export const autumnLake: SceneSource = {
  name: { de: 'Herbstsee', en: 'Autumn lake' },
  tags: ['nature', 'calm', 'cozy'],
  glsl: `
const float SHORE = -0.06;

// Clumps of leaves. xy: direction from the middle of the clump, z: 1 in the middle, 0 in the gaps.
vec3 clumps(vec2 v) {
  vec2 id = floor(v), best = vec2(0.0);
  float near = 9.0, next = 9.0;
  for (int k = 0; k < 9; k++) {
    vec2 g = id + vec2(k % 3, k / 3) - 1.0;
    vec2 o = v - g - hash2(g);
    float l = dot(o, o);
    if (l < near) { next = near; near = l; best = o; }
    else next = min(next, l);
  }
  return vec3(best, smoothstep(0.0, 0.7, sqrt(next) - sqrt(near)));
}

// One row of trees. Colour with coverage in w.
vec4 trees(vec2 q, float i, vec3 air) {
  float near = i / 2.0;
  float cells = mix(12.0, 4.6, near);
  float bank = SHORE + (0.05 + 0.09 * near) * smoothstep(0.05, 0.62, abs(q.x / aspect + 0.03)) * (2.0 - near) * 0.6;
  float up = q.y - bank;
  vec4 best = vec4(0.0);
  if (up > 2.7 / cells) return best;
  if (up > 0.0) {
    float x = q.x * cells + i * 4.3 + pick(i + 3.0) * 40.0;
    float id = floor(x);
    float leaf = noise(q * cells * 15.0 + i * 5.0) - 0.5;
    vec3 clump = clumps(q * cells * 4.4 + leaf * 0.45 + i * 9.0);
    float bumps = clump.z + leaf * 0.4;
    for (float k = -1.0; k <= 1.0; k++) {
      vec3 h = hash3(vec2(id + k, i * 3.0 + 1.0));
      vec2 o = vec2(x - id - k - 0.5 - (h.z - 0.5) * 0.6, up * cells);
      // Broad crowns on a trunk, and now and then a slim poplar.
      bool slim = h.y > 0.8;
      vec2 size = slim ? vec2(0.21, 0.95 + 0.25 * h.x) : vec2(mix(0.5, 0.74, h.x), mix(0.42, 0.72, fract(h.y * 3.0)));
      float foot = slim ? 0.1 : mix(0.16, 0.42, h.z);
      vec2 e = (o - vec2(0.0, foot + size.y)) / size;
      // Wider below the middle, like a crown that carries its own weight.
      e.x *= 1.0 + (slim ? 0.35 : 0.2) * e.y;
      float d = (length(e) - (slim ? 0.96 : 0.86) - (slim ? 0.12 : 0.24) * bumps) * min(size.x, size.y) / cells;
      float bark = max(abs(o.x + 0.03 * sin(o.y * 5.0 + h.x * 9.0)) - 0.035 - 0.02 * h.x, o.y - foot - size.y) / cells;
      float tone = fract(h.z * 7.0 + h.x);
      vec3 leaves = tone < 0.45 ? cPetal : blend(cPetal, cLeaf, tone < 0.84 ? 0.34 : 0.85);
      float light = sat(0.3 + dot(clump.xy * 0.75 + e * 0.34, vec2(-0.55, 0.72)) + 0.3 * clump.z + leaf * 0.3);
      vec3 crown = blend(leaves * mix(0.38, 0.1, uDark), blend(leaves, cGlow, 0.24), light);
      best = mix(best, vec4(blend(cDeep, cPetal, 0.12), 1.0), fill(bark));
      best = mix(best, vec4(crown, 1.0), fill(d));
    }
  }
  vec3 grass = blend(blend(cLeaf * 0.4, cDeep, 0.4), cPetal, 0.2 + 0.2 * noise(q * vec2(30.0, 90.0)));
  best = mix(best, vec4(grass, 1.0), fill(up));
  best.rgb = blend(best.rgb, air, mix(0.55, 0.04, near));
  return best;
}

vec3 land(vec2 q, float t) {
  vec3 air = blend(blend(cHaze, cAccent, 0.25), cSurface, 0.4 * (1.0 - uDark));
  // From the nearest row to the farthest, so hidden rows cost nothing.
  vec3 sum = vec3(0.0);
  float open = 1.0;
  for (float i = 2.0; i >= 0.0 && open > 0.01; i--) {
    vec4 row = trees(q + parallax(0.4 + i * 0.2), i, air);
    sum += row.rgb * row.a * open;
    open *= 1.0 - row.a;
  }
  if (open <= 0.01) return sum;
  vec2 sun = at(0.3, 0.8);
  float d = length(q - sun);
  vec3 col = blend(air, blend(cBg, cAccent2, 0.22), smoothstep(0.0, 0.55, q.y));
  col = shine(col, blend(cAccent, cGlow, 0.45), 0.5 * exp(-d * 3.0));
  float cloud = fbm3(vec2(q.x * 1.3 - t * 0.004, q.y * 5.5) + 8.0);
  col = blend(col, blend(cGlow, air, 0.35), 0.45 * smoothstep(0.5, 0.8, cloud) * smoothstep(0.1, 0.3, q.y));
  // Two hills in the distance, covered with forest.
  for (float i = 0.0; i < 2.0; i++) {
    float top = SHORE + 0.1 - 0.02 * i + (0.17 - 0.05 * i) * ridge(q.x * (1.5 + i) + pick(i) * 20.0 + i * 5.0) + 0.008 * noise1(q.x * 120.0);
    vec3 hill = blend(blend(blend(cAccent2, cAccent, 0.4 + 0.3 * i), cDeep, mix(0.35, 0.6, uDark)), air, 0.62 - 0.17 * i);
    hill = blend(hill, blend(cAccent, cGlow, 0.3), 0.16 * noise(q * vec2(40.0, 60.0)));
    col = mix(col, blend(hill, air, 0.55 * smoothstep(0.12, -0.02, q.y - SHORE)), fill(q.y - top));
  }
  return sum + col * open;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  float depth = SHORE - p.y;
  vec2 q = p;
  float ripple = 0.0, streak = 0.0;
  if (depth > 0.0) {
    float z = depth * 200.0 / (0.7 + depth * 7.0);
    ripple = noise(vec2(p.x * 7.0, z - t * 0.22)) - 0.5;
    streak = smoothstep(0.5, 0.95, noise(vec2(p.x * 1.6 + 3.0, depth * 11.0 - t * 0.012)));
    q = vec2(p.x + ripple * 0.012 * (1.0 + 2.0 * streak), SHORE + depth * 0.98 + ripple * (0.008 + depth * 0.12) * (1.0 + 2.5 * streak));
  }
  vec3 col = land(q, t);
  vec3 air = blend(blend(cHaze, cAccent, 0.25), cSurface, 0.4 * (1.0 - uDark));
  if (depth > 0.0) {
    vec3 water = blend(cDeep, cAccent2, 0.18);
    col = blend(col, water, mix(0.12, 0.5, smoothstep(0.0, 0.45, depth)) * mix(0.7, 1.0, uDark));
    col = blend(col, air, 0.2 * streak);
  }
  // Morning mist over the far shore.
  float mist = noise(vec2(p.x * 1.8 - t * 0.012, p.y * 9.0));
  col = blend(col, blend(air, cGlow, 0.3), 0.62 * exp(-abs(p.y - SHORE) * 26.0) * (0.35 + 0.8 * mist));

  // Fallen leaves float in the foreground.
  vec2 g = vec2(p.x + parallax(1.0).x, 0.0) / (depth + 0.22) * 2.6 + vec2(t * 0.006, 1.45 / (depth + 0.22));
  if (depth > 0.12) {
    vec3 h = hash3(floor(g) + 5.0);
    vec2 o = (fract(g) - 0.5 - (h.xy - 0.5) * 0.6) * rot(h.x * TAU);
    float shape = length(o * vec2(1.0, 1.9)) - 0.085 + 0.02 * abs(sin(atan(o.y, o.x) * 2.5));
    float on1 = step(0.7, h.z);
    col = blend(col, cDeep, 0.4 * on1 * smoothstep(0.03, -0.03, shape - 0.015));
    col = mix(col, blend(h.x < 0.5 ? cAccent : cAccent2, cGlow, 0.25 * h.y), on1 * smoothstep(0.012, -0.012, shape));
  }

  // Jetty with a rowing boat on the right.
  vec2 j = p + parallax(1.2);
  vec3 wood = blend(cDeep, cAccent2, 0.14);
  float edge = at(0.74, 0.0).x;
  float back = SHORE - 0.2, slope = (j.x - edge) * -0.1;
  float deck = max(edge - j.x, abs(j.y - back - slope) - 0.012 - 0.03 * sat(j.x - edge));
  float posts = 1.0;
  for (float k = 0.0; k < 4.0; k++) {
    float x0 = edge + 0.018 + k * 0.135;
    float y0 = back - (x0 - edge) * 0.1;
    posts = min(posts, box(j - vec2(x0, y0 - 0.03), vec2(0.0065 + 0.0012 * k, 0.075 + 0.008 * k)));
  }
  float mirror = max(edge - j.x, abs(j.y - back - slope + 0.12) - 0.02);
  col = blend(col, wood, 0.45 * smoothstep(0.02, -0.02, mirror + ripple * 0.02));
  col = mix(col, blend(wood, cAccent, 0.08), fill(posts));
  vec3 plank = blend(wood, blend(cAccent, cGlow, 0.3), 0.32 * smoothstep(-0.012, 0.016, j.y - back - slope) * (0.6 + 0.4 * step(0.12, fract(j.x * 34.0))));
  col = mix(col, plank, fill(deck));
  vec2 b = j - vec2(edge - 0.135, back - 0.045 + 0.0025 * sin(t * 0.5));
  b = rot(0.02 * sin(t * 0.37)) * b;
  float bow = 0.024 + 0.95 * b.x * b.x;
  float hull = max(b.y - bow, max(-b.y - 0.028 + 1.1 * b.x * b.x, abs(b.x) - 0.105 - 0.55 * b.y)) * 0.85;
  float shade = length(vec2(b.x, (b.y + 0.05) * 3.0)) - 0.115;
  col = blend(col, cDeep, 0.5 * smoothstep(0.03, -0.03, shade + ripple * 0.03));
  vec3 paint = blend(blend(cAccent, cDeep, 0.35), blend(cAccent, cGlow, 0.3), smoothstep(-0.03, 0.03, b.y));
  paint = blend(paint, cGlow, 0.7 * line(b.y - bow + 0.007, 0.0028));
  return mix(col, paint, fill(hull));
}`,
};
