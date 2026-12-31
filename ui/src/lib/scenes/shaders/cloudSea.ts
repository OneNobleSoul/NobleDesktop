import type { SceneSource } from '../types';

export const cloudSea: SceneSource = {
  name: { de: 'Über den Wolken', en: 'Above the clouds' },
  tags: ['nature', 'calm', 'light'],
  glsl: `
// Rounded lumps with creases between them, the shape of cumulus clouds.
float billow(vec2 v) {
  vec3 n = abs(vec3(noise(v), noise(TURN * v * 2.1 + 3.0), noise(v * 4.4 + 7.0)) * 2.0 - 1.0);
  return dot(n, vec3(0.62, 0.27, 0.11));
}

// Snowy summit. Returns the colour with coverage in w.
vec4 summit(vec2 q, vec2 tip, float seed, vec3 bright, vec3 shadow, vec3 low) {
  float o = q.x - tip.x;
  float crest = tip.y - abs(o) * 0.92 - 0.35 * o * o + 0.05 * (peaks(q.x * 11.0 + seed) - 0.62) * smoothstep(0.0, 0.12, abs(o)) + 0.016 * (noise1(q.x * 60.0) - 0.5);
  float down = crest - q.y;
  if (down < -px) return vec4(0.0);
  float jag = (noise1(down * 24.0 + seed) - 0.5) * 0.07 + (noise1(down * 80.0) - 0.5) * 0.018;
  float lit = smoothstep(0.004, -0.004, o + jag * smoothstep(0.0, 0.06, down));
  // Ribs run down on both sides of the crest.
  float rib = smoothstep(0.35, 0.75, noise1((abs(o) + down * 0.35) * 34.0 + seed + lit * 5.0));
  vec3 rock = blend(blend(shadow, cDeep, mix(0.38, 0.6, uDark)), blend(bright, cAccent, 0.4), lit * (0.42 + 0.3 * rib));
  rock = blend(rock, bright, 0.72 * smoothstep(0.1, 0.03, down + 0.07 * rib) * (0.35 + 0.65 * lit));
  return vec4(blend(rock, low, 0.28 + 0.5 * smoothstep(0.06, 0.3, down)), fill(-down));
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 sun = at(0.4, 0.61) + parallax(0.1);
  float d = length(p - sun);
  vec3 low = blend(blend(cSurface, cAccent, mix(0.34, 0.55, uDark)), cGlow, 0.18);
  vec3 bright = mix(blend(cSurface, vec3(1.0), 0.7), blend(cGlow, cAccent, 0.3), uDark);
  vec3 shadow = mix(blend(cHaze, cAccent2, 0.35), blend(blend(cAccent2, cBg, 0.5), cHaze, 0.4), uDark);

  // From the nearest row to the farthest, so hidden rows cost nothing.
  vec3 sum = vec3(0.0);
  float open = 1.0;
  for (float i = 5.0; i >= 0.0 && open > 0.004; i--) {
    float near = i / 5.0;
    vec2 q = p + parallax(0.25 + near * 1.2);
    float size = mix(0.13, 0.46, near);
    float drift = t * mix(0.0011, 0.0042, near);
    float base = mix(0.02, -0.43, pow(near, 0.8)) + (noise1((q.x + drift) / size * 0.42 + i * 7.0 + pick(1.0) * 30.0) - 0.5) * size * 0.75;
    if (q.y < base + size * 0.5) {
      vec2 v = vec2(q.x + drift, q.y * 1.35) / size * 1.7 + vec2(i * 13.0, t * 0.006);
      float lump = billow(v);
      // High tips are pressed down, otherwise they come off as single flakes.
      float high = (q.y - base) / size;
      float inside = (lump - 0.14) * 0.7 - high - 0.7 * smoothstep(0.08, 0.5, high);
      float cover = smoothstep(0.0, 0.035 + 0.02 * near, inside);
      if (cover > 0.0) {
        vec2 toSun = normalize(sun - q + vec2(0.0, 0.12));
        float slope = lump - billow(v + toSun * 0.22);
        float light = 0.36 + slope * 1.7 + 0.5 * exp(-inside * 3.4);
        vec3 cloud = blend(shadow, bright, sat(light));
        cloud = shine(cloud, blend(cAccent, cGlow, 0.5), 0.3 * exp(-d * 2.6) * exp(-inside * 5.0));
        cloud = blend(cloud, low, (1.0 - near) * 0.42 + 0.25 * smoothstep(0.4, 1.4, inside));
        sum += cloud * cover * open;
        open *= 1.0 - cover;
      }
    }
    if (i == 3.0 || i == 2.0) {
      vec4 peak = i == 3.0 ? summit(q, vec2(at(0.88, 0.0).x, 0.05), 3.0, bright, shadow, low) : summit(q, vec2(at(0.7, 0.0).x, 0.2), 8.0, bright, shadow, low);
      sum += peak.rgb * peak.a * open;
      open *= 1.0 - peak.a;
    }
  }
  if (open <= 0.004) return sum;

  vec3 sky = blend(low, blend(cBg, cAccent2, mix(0.42, 0.3, uDark)), smoothstep(0.0, 0.5, p.y));
  sky = shine(sky, blend(cAccent, cGlow, 0.5), 0.6 * exp(-d * 4.2));
  sky = mix(sky, blend(cGlow, cAccent, 0.06 * uDark), fill(d - 0.05));
  float cirrus = fbm3(vec2(p.x * 1.2 + t * 0.003, p.y * 8.0 - p.x * 1.6) + 5.0);
  sky = blend(sky, cGlow, 0.3 * smoothstep(0.52, 0.85, cirrus) * smoothstep(0.08, 0.3, p.y));

  // A balloon drifts over the clouds.
  vec2 b = p + parallax(0.9) - vec2(at(0.22 + 0.04 * sin(t * 0.009), 0.0).x, 0.21 + 0.018 * sin(t * 0.06));
  b /= 0.062;
  if (abs(b.x) < 1.2 && b.y < 1.2) {
    float egg = length(vec2(b.x, b.y < 0.0 ? b.y * 0.78 : b.y)) - 1.0;
    float skirt = max(abs(b.x) - 0.3 - 0.36 * (b.y + 1.62), max(b.y + 0.95, -b.y - 1.5));
    float gore = b.x / sqrt(max(1.0 - b.y * b.y * 0.6, 0.12));
    vec3 cloth = blend(cAccent2, blend(cGlow, cAccent2, 0.12), smoothstep(-0.2, 0.2, sin(gore * 3.5 * PI)));
    cloth = blend(cloth, cDeep, 0.42 * smoothstep(-0.3, 1.1, b.x * -0.9 - b.y * 0.35));
    sky = mix(sky, cloth, fill(min(egg, skirt) * 0.062));
    float rope = segment(vec2(abs(b.x), b.y), vec2(0.28, -1.48), vec2(0.17, -1.86)) * 0.062 - 0.0005;
    sky = mix(sky, cDeep, 0.7 * fill(rope));
    sky = mix(sky, blend(cDeep, cAccent, 0.2), fill((box(b - vec2(0.0, -1.98), vec2(0.16, 0.12)) - 0.03) * 0.062));
  }
  return sum + sky * open;
}`,
};
