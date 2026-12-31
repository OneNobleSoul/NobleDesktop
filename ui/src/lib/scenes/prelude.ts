import { COLOR_NAMES } from './colors';

/** Covers the canvas with one triangle, so no vertex buffer is needed. */
export const VERTEX = `#version 300 es
void main() {
  vec2 v = vec2(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0);
  gl_Position = vec4(v, 0.0, 1.0);
}`;

const colors = COLOR_NAMES.map((name, i) => `#define ${name} uColors[${i}]`).join('\n');

const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform vec2 uRes;
uniform float uTime;
uniform float uDark;
uniform vec2 uPointer;
uniform vec4 uSeed;
uniform vec3 uColors[${COLOR_NAMES.length}];
out vec4 outColor;
${colors}
#define PI 3.14159265
#define TAU 6.2831853
#define sat(x) clamp(x, 0.0, 1.0)
#define px (1.0 / uRes.y)
#define aspect (uRes.x / uRes.y)

mat2 rot(float a) { float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }

// Position of a point given as fraction of the picture. Keeps focal points in place on any aspect ratio.
vec2 at(float x, float y) { return vec2((x - 0.5) * aspect, y - 0.5); }

// Shift of a layer that follows the pointer. Near layers use a larger depth.
vec2 parallax(float depth) { return uPointer * depth * vec2(0.016, 0.01); }

float hash1(float n) { n = fract(n * 0.1031); n *= n + 33.33; n *= n + n; return fract(n); }
float hash(vec2 v) { vec3 q = fract(v.xyx * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec2 hash2(vec2 v) { vec3 q = fract(v.xyx * vec3(0.1031, 0.1030, 0.0973)); q += dot(q, q.yzx + 33.33); return fract((q.xx + q.yz) * q.zy); }
vec3 hash3(vec2 v) { vec3 q = fract(v.xyx * vec3(0.1031, 0.1030, 0.0973)); q += dot(q, q.yxz + 33.33); return fract((q.xxy + q.yzz) * q.zyx); }

// Random number that belongs to the seed.
float pick(float i) { return hash(uSeed.xy * 217.0 + i * 13.7); }
vec2 pick2(float i) { return hash2(uSeed.zw * 191.0 + i * 11.3); }

float noise1(float x) { float i = floor(x), f = x - i; f = f * f * (3.0 - 2.0 * f); return mix(hash1(i), hash1(i + 1.0), f); }
// Simplex noise with the spread of value noise. It has no visible grid, which matters in large soft shapes.
float noise(vec2 v) {
  v *= 0.45;
  vec2 i = floor(v + (v.x + v.y) * 0.36602540);
  vec2 a = v - i + (i.x + i.y) * 0.21132487;
  vec2 o = a.x > a.y ? vec2(1, 0) : vec2(0, 1);
  vec2 b = a - o + 0.21132487, c = a - 0.57735027;
  vec3 h = max(0.5 - vec3(dot(a, a), dot(b, b), dot(c, c)), 0.0);
  h *= h;
  vec3 n = vec3(dot(a, hash2(i) * 2.0 - 1.0), dot(b, hash2(i + o) * 2.0 - 1.0), dot(c, hash2(i + 1.0) * 2.0 - 1.0));
  return 0.5 + 48.0 * dot(h * h, n);
}
const mat2 TURN = mat2(0.8, 0.6, -0.6, 0.8);
float fbm2(vec2 v) { return noise(v) * 0.667 + noise(TURN * v * 2.03) * 0.333; }
float fbm3(vec2 v) { return noise(v) * 0.571 + noise(TURN * v * 2.03) * 0.286 + noise(TURN * TURN * v * 4.09) * 0.143; }
float fbm4(vec2 v) { float s = 0.0, a = 0.533; for (int i = 0; i < 4; i++) { s += a * noise(v); v = TURN * v * 2.03; a *= 0.5; } return s; }
// Height profile for hills and ridges, 0..1.
float ridge(float x) { return noise1(x) * 0.55 + noise1(x * 2.17 + 7.1) * 0.27 + noise1(x * 4.71 + 3.3) * 0.12 + noise1(x * 11.3 + 1.7) * 0.06; }
// Like ridge(), but with the sharp crests of high mountains.
float peaks(float x) {
  vec3 n = 1.0 - abs(vec3(noise1(x), noise1(x * 2.3 + 4.7), noise1(x * 5.3 + 8.9)) * 2.0 - 1.0);
  return dot(n, vec3(0.6, 0.26, 0.1)) + noise1(x * 17.0) * 0.04;
}
// Side of a mountain drawn with peaks(): 1 on flanks that rise to the right, 0 on the others.
// The edge between them zigzags down from each summit. below is measured in the units of x.
float flank(float x, float below) {
  x += (noise1(below * 7.0 + x * 0.7) - 0.5) * min(below * 0.9, 0.4) + (noise1(below * 23.0) - 0.5) * min(below * 0.25, 0.08);
  vec4 v = vec4(x + 0.05, x - 0.05, 0.0, 0.0);
  v.zw = v.xy * 2.3 + 4.7;
  vec4 n = 1.0 - abs(vec4(noise1(v.x), noise1(v.y), noise1(v.z), noise1(v.w)) * 2.0 - 1.0);
  return smoothstep(-0.03, 0.05, (n.x - n.y) * 0.6 + (n.z - n.w) * 0.26);
}

// Even steps for the eye while the rest of the shader calculates in linear light.
vec3 blend(vec3 a, vec3 b, float k) { vec3 m = mix(sqrt(a), sqrt(b), k); return m * m; }
// Light adds up on dark palettes and tints on light ones, where adding would only burn out.
vec3 shine(vec3 base, vec3 light, float k) { return mix(mix(base, light, sat(k) * 0.85), base + light * k, uDark); }

// Signed distances, negative inside. fill() and line() turn them into antialiased coverage.
float fill(float d) { return smoothstep(px, -px, d); }
float line(float d, float w) { return smoothstep(w + px, max(w - px, 0.0), abs(d)); }
float box(vec2 v, vec2 b) { vec2 d = abs(v) - b; return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0); }
float segment(vec2 v, vec2 a, vec2 b) { vec2 q = v - a, e = b - a; return length(q - e * sat(dot(q, e) / dot(e, e))); }
float smin(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }

// Round stars, one per grid cell at most. density 0..1, the brightest ones twinkle.
float stars(vec2 v, float cells, float density) {
  vec2 g = v * cells, i = floor(g);
  vec3 h = hash3(i + uSeed.zw * 97.0);
  if (h.z > density) return 0.0;
  float mag = h.z / density;
  mag = mag * mag * mag;
  float d = length(g - i - 0.2 - h.xy * 0.6) / cells;
  // Stars smaller than a pixel are drawn larger but dimmer, so small pictures do not look noisy.
  float size = mix(0.0006, 0.0019, mag), r = max(size, 0.6 * px);
  float light = smoothstep(r * 1.7, r * 0.3, d) * size / r + mag * 0.12 * exp(-d * 260.0);
  return light * mix(0.35, 1.0, mag) * (1.0 - 0.45 * mag * (0.5 + 0.5 * sin(uTime * (0.6 + h.x) + h.y * TAU)));
}
`;

const MAIN = `
void main() {
  vec2 frag = gl_FragCoord.xy;
  vec2 uv = frag / uRes;
  vec3 c = max(scene(uv, (frag - 0.5 * uRes) / uRes.y, uTime), 0.0);
  // Highlights above 1 keep their hue for longer and then run into white.
  float peak = max(c.r, max(c.g, c.b));
  float over = max(peak - 0.9, 0.0);
  float rolled = min(peak, 0.9) + over / (1.0 + over * 9.0);
  c = mix(c * (rolled / max(peak, 1e-4)), vec3(rolled), 0.4 * sat(over * 0.6));
  c = mix(c * 12.92, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c));
  // Triangular noise of one step hides banding in long gradients.
  float n = hash(frag) + hash(frag + 61.7) - 1.0;
  outColor = vec4(c + n / 255.0, 1.0);
}`;

export const fragmentSource = (glsl: string): string => `${HEAD}\n${glsl}\n${MAIN}`;

/** Used when a driver refuses a shader: a quiet gradient instead of a black screen. */
export const PLAIN_GLSL = 'vec3 scene(vec2 uv, vec2 p, float t) { return blend(cHaze, cBg, smoothstep(0.0, 0.9, uv.y)); }';
