import type { SceneSource } from '../types';

export const ocean: SceneSource = {
  name: { de: 'Offenes Meer', en: 'Open sea' },
  tags: ['nature', 'calm'],
  glsl: `
const float HORIZON = -0.04;

vec3 sky(vec2 q, vec2 sun, float t, float detail) {
  float h = q.y - HORIZON;
  vec3 low = blend(cSurface, cAccent, mix(0.35, 0.42, uDark));
  vec3 col = blend(low, blend(cBg, cAccent2, mix(0.2, 0.14, uDark)), smoothstep(0.0, 0.52, h));
  float d = length(q - sun);
  col = shine(col, blend(cAccent, cGlow, 0.35), 0.5 * exp(-d * 5.0) + 0.16 * exp(-abs(h) * 16.0));
  if (detail > 0.5) {
    float bank = fbm4(vec2(q.x * 1.5 + t * 0.006, h * 7.5 - q.x * 0.5));
    float cover = smoothstep(0.46, 0.72, bank) * smoothstep(0.02, 0.12, h) * smoothstep(0.56, 0.3, h);
    float rim = smoothstep(0.46, 0.53, bank) * smoothstep(0.62, 0.53, bank);
    vec3 cloud = blend(blend(cBg, cAccent2, 0.4), cGlow, rim * exp(-d * 2.2) * 0.9);
    col = blend(col, cloud, cover * 0.62);
  }
  return mix(col, blend(cGlow, cAccent, 0.1 * uDark), fill(d - 0.063));
}

// Slope of the waves at a point of the sea surface.
vec2 swell(vec2 w, float t) {
  float a = noise(w * vec2(0.8, 1.7) + vec2(t * 0.16, t * 0.42));
  float b = noise(w * vec2(1.9, 3.7) + vec2(-t * 0.22, t * 0.55) + a * 1.5);
  float c = noise(w * vec2(4.6, 8.3) + vec2(t * 0.35, t * 0.8) + b * 2.0);
  float d = noise(w * vec2(11.0, 23.0) + vec2(-t * 0.6, t * 1.1) + c * 1.5);
  return vec2((b - 0.5) * 0.8 + (c - 0.5) * 0.9, (a - 0.5) * 0.8 + (b - 0.5) * 0.6 + (c - 0.5) * 0.6 + (d - 0.5) * 0.45);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.3);
  vec2 sun = at(0.68, 0.61);
  vec3 col;
  if (q.y > HORIZON) {
    col = sky(q, sun, t, 1.0);
  } else {
    float below = HORIZON - q.y;
    float z = 0.42 / (below + 0.012);
    vec2 n = swell(vec2(q.x * z, z) * 2.3 + pick2(1.0) * 40.0, t * 0.6);
    float calm = 1.0 / (1.0 + z * 0.055);
    n *= mix(0.35, 1.0, calm);
    vec2 r = vec2(q.x + n.x * 0.05, HORIZON + below * 0.75 + abs(n.y) * 0.3);
    col = sky(r, sun, t, 0.0);
    vec3 body = blend(cDeep, blend(cBg, cAccent2, 0.5), mix(0.62, 0.4, uDark));
    float fresnel = mix(0.88, 0.3, smoothstep(0.0, 0.42, below)) + n.y * 0.55;
    col = blend(body, col, sat(fresnel));
    // Sun path: narrow at the horizon, broken into sparks towards the viewer.
    float path = exp(-pow(abs(q.x - sun.x) / (0.05 + below * 0.42), 2.0));
    float spark = smoothstep(0.1, 0.42, n.y + n.x * 0.35 + 0.16 * path);
    col = shine(col, blend(cGlow, cAccent, 0.2), path * (spark * 1.15 + 0.16) * mix(1.0, 0.75, smoothstep(0.1, 0.45, below)));
    col = blend(col, sky(vec2(q.x, HORIZON + 0.01), sun, t, 0.0), 0.8 * exp(-below * 60.0));
  }
  // A small sailing boat near the sun path.
  vec2 b = (p + parallax(0.5) - vec2(sun.x - 0.31 + 0.03 * sin(t * 0.011), HORIZON - 0.012)) / 0.052;
  b *= rot(0.05 * sin(t * 0.5));
  if (abs(b.x) < 1.6 && b.y > -1.2 && b.y < 2.0) {
    float hull = max(abs(b.x + b.y * 0.1) - 0.62 - b.y * 0.7, abs(b.y + 0.02) - 0.13);
    float sail = max(max(b.x - 0.02, -b.x - (1.55 - b.y) * 0.42), 0.2 - b.y);
    float jib = max(max(-b.x + 0.07, b.x - (1.25 - b.y) * 0.45), 0.24 - b.y);
    float ship = min(hull, min(sail, jib)) * 0.052;
    col = mix(col, blend(cDeep, cAccent2, 0.12), fill(ship) * 0.94);
    float mirror = max(abs(b.x) - 0.6 + abs(b.y) * 0.4, abs(b.y + 0.6) - 0.5) * 0.052;
    col = blend(col, cDeep, 0.35 * smoothstep(0.012, -0.012, mirror) * step(b.y, -0.1));
  }
  return col;
}`,
};
