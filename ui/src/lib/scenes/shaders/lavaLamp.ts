import type { SceneSource } from '../types';

export const lavaLamp: SceneSource = {
  name: { de: 'Lavalampe', en: 'Lava lamp' },
  tags: ['abstract', 'cozy'],
  glsl: `
// Sum of all blobs with its gradient. x: field, yz: gradient.
vec3 wax(vec2 q, float t, float seed) {
  vec3 f = vec3(0.0);
  float own = pick(1.0) * 50.0;
  for (float i = 0.0; i < 9.0; i++) {
    vec3 h = hash3(vec2(i * 5.0 + seed, own));
    // Neighbours start at opposite heights, so the picture is never empty.
    float rise = t * (0.0035 + 0.0022 * h.x) + i * 0.38 + h.y * 0.2;
    // Up and down at an even pace, slower only at the ends.
    float way = abs(fract(rise) - 0.5) * 4.0 - 1.0;
    float high = way * (1.2 - 0.2 * way * way * way * way);
    vec2 c = vec2((i / 8.0 - 0.5) * 1.05 * aspect + 0.08 * sin(rise * 10.7 + i), 0.43 * high);
    float r = mix(0.06, 0.155, h.z);
    vec2 o = (q - c) * vec2(1.0, 1.0 - 0.28 * way * way);
    float l = dot(o, o) + 0.0012;
    float k = r * r / l;
    f += vec3(k, -2.0 * k * o / l);
  }
  // Wax collects at the bottom.
  float pool = exp(-(q.y + 0.5) * 11.0) * 0.85;
  return f + vec3(pool, 0.0, -11.0 * pool);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  float heat = smoothstep(0.6, -0.6, p.y);
  vec3 col = blend(blend(cBg, cDeep, 0.4 * uDark), blend(cHaze, cAccent2, 0.55), heat * mix(0.75, 0.62, uDark));
  col = shine(col, cAccent, 0.16 * exp(-(p.y + 0.5) * 3.2));

  // Large soft shapes far behind the glass.
  float back = wax(p * 0.72 + vec2(0.23, 0.05) + parallax(0.3), t * 0.7, 40.0).x;
  col = blend(col, blend(cAccent2, cAccent, uv.y * 0.6), 0.32 * smoothstep(0.75, 1.5, back));

  vec3 f = wax(p + parallax(0.9), t, 0.0);
  float d = (1.0 - f.x) / max(length(f.yz), 0.5);
  float body = fill(d);
  float deep = sat(1.0 - 1.0 / max(f.x, 1.0));
  // The field turns into a dome: flat in the middle, steep at the edge.
  vec3 n = normalize(vec3(-f.yz / (length(f.yz) + 4.0) * 1.25 * pow(1.0 - deep, 1.6), 0.18 + deep));
  float hot = smoothstep(0.55, -0.55, p.y - n.y * 0.12);
  vec3 wax1 = blend(cAccent2, cAccent, hot);
  float under = sat(-n.y * 0.9 + 0.15);
  vec3 skin = blend(wax1, cDeep, 0.42 * sat(n.y * 0.55 + n.x * 0.3) * mix(0.6, 1.0, uDark));
  skin = blend(skin, blend(cAccent, cGlow, 0.62), under * 0.62 * (0.35 + 0.65 * hot));
  skin = shine(skin, cGlow, 0.26 * pow(1.0 - n.z, 2.0));
  // No reflection in the saddle between two blobs, where the slope flips over.
  float slope = smoothstep(3.0, 14.0, length(f.yz) / max(f.x, 1.0));
  skin = shine(skin, cGlow, 0.55 * slope * smoothstep(0.93, 0.995, dot(n, normalize(vec3(-0.42, 0.55, 0.72)))));
  col = mix(col, skin, body);
  // Light that leaks from the wax into the liquid.
  return shine(col, wax1, 0.2 * exp(-max(d, 0.0) * 13.0) * (1.0 - body));
}`,
};
