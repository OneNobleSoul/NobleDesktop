import type { SceneSource } from '../types';

export const desertNight: SceneSource = {
  name: { de: 'Wüstennacht', en: 'Desert night' },
  tags: ['nature', 'space', 'dark'],
  glsl: `
vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.15);
  vec3 glow = blend(cAccent, cAccent2, 0.35);
  float up = p.y + 0.24;
  vec3 col = blend(blend(cHaze, cAccent2, 0.2), blend(cBg, cDeep, 0.45 * uDark), smoothstep(0.0, 0.62, up));
  col = shine(col, glow, 0.5 * exp(-max(up, 0.0) * 5.2));

  // The Milky Way rises from the horizon to the upper right.
  vec2 m = rot(0.98) * (q - at(0.4, 0.55));
  float band = exp(-m.y * m.y * 21.0);
  float cloud = fbm4(m * vec2(2.2, 4.4) + pick2(1.0) * 20.0);
  float dust = fbm3(m * vec2(3.0, 8.5) + 11.0 + cloud * 1.5);
  float milk = band * smoothstep(0.22, 0.85, cloud) * smoothstep(-0.05, 0.3, up);
  milk *= 1.0 - 0.85 * smoothstep(0.48, 0.66, dust) * exp(-m.y * m.y * 90.0);
  col = shine(col, blend(blend(cAccent2, cAccent, smoothstep(-0.5, 0.7, m.x)), cGlow, 0.3), milk * mix(0.75, 0.68, uDark));
  vec3 ink = mix(blend(cAccent2, cText, 0.4), vec3(1.0), uDark);
  float sky = smoothstep(0.0, 0.25, up);
  col = shine(col, ink, sky * (stars(q, 15.0, 0.42) + 0.7 * stars(q * rot(0.6), 31.0, 0.3 + 0.3 * band) + 0.55 * stars(q * rot(1.3), 58.0, 0.15 + 0.6 * band)));
  // A shooting star every now and then.
  float turn = floor(t / 17.0), k = fract(t / 17.0) * 17.0;
  vec2 s0 = at(0.25 + 0.5 * hash1(turn), 0.92 - 0.2 * hash1(turn + 5.0));
  vec2 dir = normalize(vec2(hash1(turn + 9.0) < 0.5 ? -1.0 : 1.0, -0.45));
  vec2 s = q - s0 - dir * k * 0.75;
  float back = -dot(s, dir);
  col = shine(col, ink, step(k, 0.8) * step(0.0, back) * exp(-back * 16.0) * smoothstep(0.0022, 0.0, abs(dot(s, vec2(-dir.y, dir.x)))) * (1.0 - k / 0.8));

  // Table mountains with layered rock.
  for (float i = 0.0; i < 3.0; i++) {
    float near = i / 2.0;
    vec2 r = p + parallax(0.35 + near * 0.5);
    float cells = mix(2.6, 1.15, near);
    float x = r.x * cells + pick(i + 6.0) * 30.0 + i * 0.37;
    float id = floor(x), f = fract(x) - 0.5;
    vec3 h = hash3(vec2(id, i * 5.0 + 2.0));
    float ragged = (noise1(r.y * 60.0 + id * 9.0) - 0.5) * 0.012 + (noise1(r.y * 170.0 + id) - 0.5) * 0.005;
    float ground = mix(-0.225, -0.315, near) + 0.012 * ridge(r.x * 6.0 + i * 9.0);
    float tall = mix(0.05, 0.2, h.x) * mix(0.8, 1.35, near);
    float half1 = mix(0.05, 0.15, h.y) * mix(0.75, 1.0, near);
    float y = r.y - ground;
    float cx = abs(f - (h.z - 0.5) * 0.35) / cells;
    // Steep wall on top of a slope of rubble.
    float wallEdge = cx - half1 - ragged;
    float top = tall + 0.006 * step(0.5, noise1(r.x * 55.0 + id));
    float rubble = y - (tall * 0.42) * exp(-max(cx - half1, 0.0) * 15.0) * smoothstep(0.5, 0.34, abs(f));
    float mesa = min(max(wallEdge, y - top), rubble);
    mesa = h.x < 0.22 ? y : min(mesa, y);
    vec3 rock = blend(blend(glow, cHaze, 0.45), cDeep, mix(0.42, 0.9, near));
    float strata = 0.5 + 0.5 * sin((r.y + 0.008 * noise1(r.x * 9.0)) * mix(420.0, 230.0, near));
    float face = smoothstep(half1, -half1 * 0.3, f / cells - (h.z - 0.5) * 0.35 / cells);
    rock = blend(rock, glow, (0.06 + 0.1 * strata + 0.18 * face) * step(0.0, y) * (1.0 - near * 0.45));
    rock = blend(rock, blend(glow, cHaze, 0.5), 0.45 * (1.0 - near) * smoothstep(0.08, 0.0, y));
    col = mix(col, rock, fill(mesa));
  }

  // Foreground with cacti and a tent that glows from inside.
  vec2 n = p + parallax(1.1);
  float ground = -0.375 + 0.02 * sin(n.x * 2.6 + 1.0) + 0.012 * ridge(n.x * 8.0);
  vec3 soil = blend(cDeep, glow, 0.05);
  float cactus = 1.0;
  for (float i = 0.0; i < 4.0; i++) {
    vec2 c = n - vec2((vec4(0.9, 0.22, 0.075, 0.965)[int(i)] - 0.5) * aspect, -0.4);
    float size = vec4(1.0, 0.42, 0.72, 0.5)[int(i)];
    c /= size;
    c.x += 0.02 * c.y;
    float body = segment(c, vec2(0.0, 0.0), vec2(0.0, 0.27)) - 0.0185;
    float left = min(segment(c, vec2(0.0, 0.11), vec2(-0.052, 0.12)), segment(c, vec2(-0.052, 0.12), vec2(-0.056, 0.2))) - 0.0125;
    float right = min(segment(c, vec2(0.0, 0.15), vec2(0.048, 0.16)), segment(c, vec2(0.048, 0.16), vec2(0.05, 0.225))) - 0.0115;
    cactus = min(cactus, min(body, min(left, right)) * size);
  }
  col = mix(col, blend(cDeep, glow, 0.04), fill(cactus));
  vec2 tent = n - vec2((0.7 - 0.5) * aspect, -0.362);
  float cloth = max(abs(tent.x) * 0.86 + tent.y * 0.86 - 0.058, -tent.y - 0.01);
  float flame = 0.9 + 0.1 * noise1(t * 1.3);
  vec3 lit = blend(blend(cAccent, cGlow, 0.45), blend(cAccent2, cAccent, 0.4), smoothstep(0.0, 0.075, length(tent - vec2(0.0, 0.012)))) * flame;
  float seam = line(abs(tent.x) * 1.5 + tent.y - 0.062, 0.0011) * step(tent.y, 0.062);
  col = mix(col, mix(lit, soil, seam * 0.7), fill(cloth));
  float below = ground - n.y;
  vec3 land = shine(soil, blend(cAccent, cGlow, 0.3), 0.35 * exp(-length(vec2(tent.x, tent.y * 2.2 + 0.03)) * 12.0) * flame);
  col = mix(col, land, fill(-below));
  return shine(col, glow, 0.16 * exp(-length(tent) * 9.0) * flame);
}`,
};
