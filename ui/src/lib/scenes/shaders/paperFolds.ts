import type { SceneSource } from '../types';

export const paperFolds: SceneSource = {
  name: { de: 'Papierfächer', en: 'Paper fans' },
  tags: ['abstract', 'light'],
  glsl: `
// One pleated fan. Returns the colour with coverage in w, y shadow through the last argument.
vec4 fan(vec2 q, float r, float pleats, float turn, vec3 tone, vec3 trim, out float gap) {
  float d = length(q);
  float a = (atan(q.y, q.x) + turn) / TAU * pleats;
  float side = abs(fract(a) - 0.5) * 2.0;
  // The rim is a zigzag because the paper is folded.
  float rim = r * (1.0 - 0.035 * side);
  gap = d - rim;
  float cover = fill(gap);
  if (cover <= 0.0) return vec4(0.0);
  // Each pleat has two faces. How bright they are depends on the angle to the light at the upper left.
  float middle = (floor(a) + 0.5) / pleats * TAU - turn;
  float face = fract(a) < 0.5 ? 1.0 : -1.0;
  vec2 normal = vec2(-sin(middle), cos(middle)) * face;
  float light = dot(normal, normalize(vec2(-0.62, 0.78)));
  float crease = smoothstep(0.0, 0.16, min(side, 1.0 - side));
  float ringA = step(0.82 * r, d) * step(d, 0.9 * r), ringB = step(0.935 * r, d) * step(d, 0.955 * r);
  float ringC = step(d, 0.42 * r) * step(0.36 * r, d);
  vec3 col = mix(tone, trim, max(ringA, max(ringB, ringC)));
  col = light > 0.0 ? blend(col, cGlow, light * mix(0.42, 0.3, uDark)) : blend(col, cDeep, -light * mix(0.36, 0.56, uDark));
  col = blend(col, cDeep, 0.13 * (1.0 - crease));
  col = blend(col, cDeep, 0.4 * exp(-d / r * 6.5));
  // Small paper disc in the centre.
  float hub = d - r * 0.115;
  col = mix(col, blend(trim, cGlow, 0.15 + 0.25 * sat(q.y / r * 5.0)), fill(hub));
  return vec4(col, cover);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  float grain = noise(p * vec2(190.0, 240.0)) - 0.5;
  vec3 col = blend(cBg, cSurface, 0.6 * uv.y);
  col = blend(col, cHaze, 0.4 * smoothstep(0.1, 1.0, uv.x - uv.y * 0.5));
  for (float i = 0.0; i < 11.0; i++) {
    // The bouquet grows out of the lower right corner and leaves the left side empty.
    vec3 h = hash3(vec2(i * 3.0, 1.0 + pick(1.0) * 50.0));
    float k = i / 10.0;
    float a = mix(0.02, 1.62, fract(i * 0.381 + 0.1));
    float reach = mix(0.86, 0.14, k) + 0.08 * (h.y - 0.5);
    vec2 c = at(1.0, 0.0) + vec2(-cos(a) * reach * 1.05, sin(a) * reach * 0.98) + parallax(0.2 + k);
    float r = mix(0.15, 0.27, h.x) * mix(0.9, 1.25, k);
    float turn = h.z * TAU + 0.16 * sin(t * 0.05 + i * 1.9);
    int tone = int(mod(i, 5.0));
    vec3 body = tone == 0 ? cAccent : (tone == 1 ? blend(cSurface, cHaze, 0.35) : (tone == 2 ? cAccent2 : (tone == 3 ? blend(cAccent, cGlow, 0.5) : blend(cAccent2, cDeep, 0.4))));
    vec3 trim = tone == 1 ? cAccent2 : (tone == 0 ? blend(cGlow, cAccent, 0.12) : (tone == 2 ? blend(cSurface, cAccent2, 0.12) : cAccent));
    float gap;
    // Soft shadow on everything below, it falls to the lower right.
    float shade = length(p - c - vec2(0.012, -0.018)) - r;
    if (shade > 0.05) continue;
    col = blend(col, cDeep, mix(0.34, 0.75, uDark) * smoothstep(0.045, -0.02, shade));
    vec4 f = fan(p - c, r, floor(mix(26.0, 44.0, h.y)), turn, body, trim, gap);
    col = mix(col, f.rgb, f.a);
  }
  return col * (1.0 + grain * mix(0.05, 0.09, uDark));
}`,
};
