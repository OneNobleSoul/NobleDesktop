import type { SceneSource } from '../types';

export const snowfield: SceneSource = {
  name: { de: 'Hütte im Schnee', en: 'Cabin in the snow' },
  tags: ['nature', 'cozy'],
  glsl: `
float fir(vec2 q, float tall, float seed) {
  float y = q.y / tall, down = 1.0 - y;
  float tier = fract(down * 5.5 + seed);
  float width = tall * (0.02 + 0.25 * down * (0.45 + 0.55 * tier));
  return max(abs(q.x) - width, max(q.y - tall, -q.y)) * 0.75;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec3 low = blend(blend(cHaze, cAccent2, 0.25), cSurface, 0.3 * (1.0 - uDark));
  vec3 col = blend(low, blend(cBg, cDeep, 0.25 * uDark), smoothstep(-0.15, 0.5, p.y));
  col = shine(col, mix(cAccent2, vec3(1.0), uDark), stars(p + parallax(0.1), 21.0, 0.32) * smoothstep(0.0, 0.3, p.y));
  vec2 moon = p - at(0.22, 0.78) + parallax(0.1);
  col = shine(col, blend(cGlow, cAccent2, 0.3), 0.26 * exp(-length(moon) * 5.0));
  col = mix(col, blend(cGlow, vec3(1.0), 0.4), fill(length(moon) - 0.034));

  vec3 snowLit = mix(vec3(0.93, 0.95, 1.0) * 0.96, blend(blend(cText, cAccent2, 0.22), cHaze, 0.42), uDark);
  vec3 snowShade = blend(blend(cHaze, cAccent2, 0.35), cBg, mix(0.05, 0.35, uDark));
  vec3 warm = blend(cAccent, cGlow, 0.25);
  vec3 wood = blend(cDeep, cAccent2, 0.08);
  vec2 hut = at(0.68, 0.385) + vec2(0.0, 0.0);

  for (float i = 0.0; i < 4.0; i++) {
    float near = i / 3.0;
    vec2 q = p + parallax(0.3 + near * 0.8);
    float base = mix(-0.02, -0.4, pow(near, 0.8));
    float top = base + (0.15 - 0.08 * near) * (ridge(q.x * mix(1.7, 0.9, near) + pick(i + 1.0) * 20.0) - 0.45);
    // Flat ground for the cabin on the third ridge.
    if (i == 2.0) top = mix(top, hut.y + 0.004 - 0.05 * pow(q.x - hut.x, 2.0), exp(-pow((q.x - hut.x) * 3.4, 2.0)));

    // Firs on the crest of the two middle ridges.
    if (i == 1.0 || i == 2.0) {
      float cells = i == 1.0 ? 17.0 : 8.0;
      float x = q.x * cells + i * 3.7;
      vec3 h = hash3(vec2(floor(x), i + 3.0));
      float gapAround = i == 2.0 ? smoothstep(0.2, 0.32, abs(q.x - hut.x)) : 1.0;
      float shown = step(i == 1.0 ? 0.35 : 0.5, h.z) * step(0.5, gapAround);
      float tall = mix(0.07, 0.13, h.x) * (i == 1.0 ? 0.62 : 1.25);
      vec2 f = vec2((fract(x) - 0.5 - (h.y - 0.5) * 0.3) / cells, q.y - top + 0.012);
      float tree = fir(f, tall, h.x) + (1.0 - shown);
      float load = smoothstep(0.3, 0.75, fract((1.0 - f.y / tall) * 5.5 + h.x) + f.x / tall * 0.9);
      vec3 needles = blend(blend(low, cDeep, mix(0.55, 0.9, near)), snowLit, (1.0 - load) * 0.55);
      col = mix(col, needles, fill(tree));
    }

    if (i == 2.0) {
      vec2 h = q - hut;
      // Smoke rises from the chimney and is blown to the left.
      vec2 s = h - vec2(0.048, 0.137);
      if (s.y > 0.0) {
        float wide = 0.006 + s.y * 0.17;
        float bend = -0.75 * s.y * s.y - 0.02 * sin(s.y * 21.0 - t * 0.5) * smoothstep(0.0, 0.1, s.y);
        float puff = smoothstep(wide, wide * 0.1, abs(s.x - bend)) * (0.4 + 0.9 * noise(vec2(s.x * 26.0, s.y * 17.0 - t * 0.35)));
        col = blend(col, blend(snowLit, low, 0.3), puff * exp(-s.y * 6.5) * 0.75);
      }
      float wall = box(h - vec2(0.0, 0.034), vec2(0.07, 0.036));
      float roofLine = 0.118 - abs(h.x) * 0.78;
      float gable = max(h.y - roofLine, max(abs(h.x) - 0.07, 0.05 - h.y));
      float chimney = box(h - vec2(0.048, 0.108), vec2(0.008, 0.026));
      col = mix(col, blend(wood, warm, 0.05), fill(chimney));
      col = mix(col, blend(wood, warm, 0.1 + 0.05 * step(0.5, fract(h.y * 105.0))), fill(min(wall, gable)));
      float roof = max(abs(h.y - roofLine - 0.006) - 0.0095, abs(h.x) - 0.096);
      col = mix(col, blend(snowLit, snowShade, 0.5 * step(0.0, h.x)), fill(roof * 0.8));
      col = mix(col, snowLit, fill(box(h - vec2(0.048, 0.1365), vec2(0.0095, 0.0035))));
      vec2 w = vec2(abs(h.x) - 0.036, h.y - 0.037);
      float pane = box(w, vec2(0.0145, 0.0135));
      float flicker = 0.92 + 0.08 * noise1(t * 1.7);
      col = mix(col, blend(cGlow, warm, 0.55) * mix(1.0, 1.15, uDark) * flicker, fill(pane));
      col = mix(col, wood, max(line(w.x, 0.001), line(w.y, 0.001)) * fill(pane));
      col = mix(col, blend(wood, cDeep, 0.5), fill(box(h - vec2(0.0, 0.02), vec2(0.0115, 0.0225))));
      col = shine(col, warm, 0.3 * exp(-length(h - vec2(0.0, 0.035)) * 15.0) * flicker);
    }

    float below = top - q.y;
    float drift = noise(vec2(q.x * 3.2 + i * 5.0, below * 9.0 + q.x * 1.4));
    vec3 snow = blend(snowLit, snowShade, sat(0.12 + 0.62 * smoothstep(0.0, 0.2, below) + (drift - 0.5) * 0.75));
    snow = blend(low, snow, mix(0.42, 1.0, near));
    if (i == 2.0) {
      // Light from the windows lies on the snow, with a path to the door.
      vec2 g = q - hut;
      float pool = exp(-pow(abs(abs(g.x) - 0.036 - below * 0.22) / (0.02 + below * 0.32), 2.0)) * exp(-below * 13.0);
      snow = shine(snow, warm, pool * mix(0.8, 0.6, uDark));
      float path = abs(g.x + 0.05 * sin(below * 24.0) * smoothstep(0.0, 0.1, below)) - 0.008 - below * 0.09;
      snow = blend(snow, snowShade, 0.55 * smoothstep(0.006, -0.004, path) * step(0.0, below));
    }
    col = mix(col, snow, fill(-below));
  }

  // Snow in three depths, the nearest flakes are out of focus.
  for (float i = 0.0; i < 3.0; i++) {
    float size = 19.0 - i * 6.0;
    vec2 g = (p + parallax(0.8 + i * 0.4)) * size;
    g += vec2(t * (0.12 + 0.06 * i) + 0.3 * sin(g.y * 0.7 + t * 0.2 + i), t * (0.42 + 0.1 * i));
    vec3 h = hash3(floor(g) + i * 21.0);
    float r = 0.035 + 0.05 * h.z + i * 0.02;
    float flake = smoothstep(r, r * mix(0.5, 0.0, i / 2.0), length(fract(g) - 0.2 - h.xy * 0.6)) * step(0.45, h.z);
    col = blend(col, mix(vec3(1.0), snowLit, 0.2), flake * mix(0.85, 0.35, i / 2.0));
  }
  return col;
}`,
};
