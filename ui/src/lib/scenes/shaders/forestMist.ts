import type { SceneSource } from '../types';

export const forestMist: SceneSource = {
  name: { de: 'Wald im Nebel', en: 'Misty forest' },
  tags: ['nature', 'calm'],
  glsl: `
// A row of firs. Returns the distance to the nearest one, negative inside.
float firs(vec2 q, float cells, float row, float open) {
  float x = q.x * cells + row * 5.3 + pick(row) * 30.0;
  float id = floor(x);
  float best = 1.0;
  for (float k = -1.0; k <= 1.0; k++) {
    vec3 h = hash3(vec2(id + k, row * 3.0));
    float cx = (x - id - k - 0.5 - (h.y - 0.5) * 0.9) / cells;
    // Trees near the glade stay small, so the light keeps its room.
    float side = abs((q.x - cx) / aspect - 0.13);
    float tall = mix(1.1, 2.2, h.x) / cells * mix(1.0, smoothstep(0.02, 0.36, side) * 1.35, open);
    float y = q.y / max(tall, 1e-3);
    if (y > 1.02) continue;
    float down = 1.0 - y;
    // Branches hang in tiers that get wider towards the ground.
    float tiers = down * mix(11.0, 16.0, h.z) + h.x;
    float tier = fract(tiers);
    float reach = 0.55 + 0.45 * tier + 0.22 * (hash1(floor(tiers) + h.z * 40.0 + step(0.0, cx) * 7.0) - 0.5);
    float width = tall * (0.008 + 0.19 * pow(max(down, 0.0), 0.8) * reach);
    float ragged = (noise1(y * 130.0 + h.z * 50.0 + step(0.0, cx) * 31.0) - 0.5) * 0.034 * tall * smoothstep(0.0, 0.25, down);
    best = min(best, max(abs(cx) - width - ragged, (y - 1.0) * tall) * 0.8);
  }
  return best;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 sun = at(0.63, 0.72) + parallax(0.1);
  float d = length((p - sun) * vec2(0.8, 1.0));
  vec3 air = blend(blend(cHaze, cAccent, 0.2), cSurface, 0.45 * (1.0 - uDark));
  vec3 bright = blend(cGlow, cAccent, mix(0.1, 0.45, uDark));

  // From the nearest row to the farthest, so hidden rows cost nothing. Sums up roots like blend().
  vec3 sum = vec3(0.0);
  float open = 1.0;
  float glow = exp(-d * 2.2);
  for (float i = 5.0; i >= 0.0 && open > 0.015; i--) {
    float near = i / 5.0;
    vec2 q = p + parallax(0.2 + near * 1.1);
    float bowl = q.x / aspect - 0.13;
    float ground = mix(-0.05, -0.5, near) + 0.018 * sin(q.x * 5.0 + i * 1.7) + (0.16 + 0.3 * near) * bowl * bowl;
    float up = q.y - ground;
    // A bank of mist lies between this row and the nearer one.
    if (up < 0.45) {
      float bank = noise(vec2(q.x * 1.9 + t * (0.008 + 0.006 * i), q.y * 4.8 + i * 5.0));
      float fog = smoothstep(mix(0.3, 0.24, near), -0.02, up + (bank - 0.5) * 0.3) * mix(0.64, 0.12, near);
      sum += sqrt(blend(air, bright, 0.55 * glow)) * fog * open;
      open *= 1.0 - fog;
    }
    float cells = mix(14.0, 2.0, pow(near, 0.75));
    if (up > 3.1 / cells) continue;
    float cover = up < 0.0 ? 1.0 : smoothstep(px + (1.0 - near) * 0.0016, -px, firs(vec2(q.x, up), cells, i + 1.0, near));
    vec3 wood = blend(blend(cAccent2, cAccent, 0.5), cDeep, mix(0.45, 0.97, near));
    wood = blend(air, wood, mix(0.22, 1.0, pow(near, 1.25)));
    sum += sqrt(blend(wood, bright, 0.3 * exp(-d * 4.0) * (1.0 - near * 0.6))) * cover * open;
    open *= 1.0 - cover;
  }
  if (open > 0.015) {
    vec3 sky = blend(blend(air, blend(cBg, cAccent2, 0.12), 0.6 * smoothstep(0.1, 1.0, d)), bright, 0.66 * exp(-d * 2.7));
    sum += sqrt(blend(sky, bright, 0.5 * smoothstep(0.07, 0.03, length(p - sun)))) * open;
  }
  vec3 col = sum * sum;

  // Light falls through the crowns in broad shafts.
  vec2 r = p - sun;
  float angle = atan(r.x, -r.y);
  float shafts = noise(vec2(angle * 6.0 + pick(2.0) * 9.0, t * 0.03)) * 0.65 + noise(vec2(angle * 15.0, t * 0.05 + 4.0)) * 0.35;
  shafts = smoothstep(0.4, 0.95, shafts) * smoothstep(1.5, 0.2, abs(angle)) * smoothstep(0.02, 0.25, d) * exp(-d * 2.4);
  return shine(col, blend(bright, air, 0.35), shafts * mix(0.5, 0.42, uDark));
}`,
};
