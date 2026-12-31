import type { SceneSource } from '../types';

export const bokeh: SceneSource = {
  name: { de: 'Lichtpunkte', en: 'Soft lights' },
  tags: ['abstract', 'cozy'],
  glsl: `
// Lights on a hanging cable. blur is the radius of a lens disc in the same units as q.
vec3 garland(vec3 col, vec2 q, float i, float blur, float t) {
  float gap = 0.17 + blur * 1.1;
  float sag = 0.1 + 0.05 * pick(i);
  float w = 1.7 + pick(i + 9.0);
  float shift = pick(i + 20.0) * 3.0;
  float u = (q.x + shift) / w;
  float curve = 4.0 * sag * (fract(u) - 0.5) * (fract(u) - 0.5) - sag;
  if (abs(q.y - curve) > mix(0.16, 0.4, smoothstep(0.0, 0.05, blur))) return col;
  // Cables that are in focus are visible, the others dissolve.
  float wire = abs(q.y - curve) / sqrt(1.0 + pow(8.0 * sag * (fract(u) - 0.5) / w, 2.0));
  col = blend(col, cDeep, 0.75 * smoothstep(0.0013 + blur * 0.5 + px, blur * 0.1, wire) * exp(-blur * 90.0));
  float base = floor(q.x / gap);
  for (float k = -1.0; k <= 1.0; k++) {
    float id = base + k;
    vec3 h = hash3(vec2(id, i * 17.0 + pick(3.0) * 90.0));
    float x = (id + 0.5 + (h.x - 0.5) * 0.3) * gap;
    float v = (x + shift) / w;
    vec2 c = vec2(x, 4.0 * sag * (fract(v) - 0.5) * (fract(v) - 0.5) - sag - 0.019);
    c.x += 0.004 * sin(t * 0.35 + v * 3.0);
    vec2 o = q - c;
    float r = 0.0085 + blur;
    float d = length(o * vec2(1.0, blur > 0.01 ? 1.0 : 0.82));
    float soft = 0.0015 + blur * 0.16 + px;
    float disc = smoothstep(r + soft, r - soft, d);
    float rim = 0.68 + 0.55 * smoothstep(r * 0.45, r * 0.95, d);
    float glimmer = 0.82 + 0.18 * sin(t * (0.3 + h.y * 0.5) + h.z * TAU);
    vec3 tint = h.z < 0.5 ? blend(cAccent, cGlow, 0.25) : (h.z < 0.8 ? cAccent2 : blend(cGlow, cAccent, 0.35));
    float strength = mix(1.15, 0.36, smoothstep(0.0, 0.09, blur)) * glimmer;
    col = shine(col, tint, disc * rim * strength * mix(0.9, 1.0, uDark));
    col = shine(col, tint, 0.2 * exp(-d * mix(26.0, 9.0, smoothstep(0.0, 0.05, blur))) * strength);
    if (blur < 0.004) {
      // Socket and filament of the sharp bulbs.
      col = mix(col, cDeep, 0.9 * fill(box(o - vec2(0.0, 0.0125), vec2(0.0036, 0.0055))));
      col = shine(col, cGlow, 0.9 * exp(-abs(o.x) * 900.0 - abs(o.y) * 160.0));
    }
  }
  return col;
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec3 col = blend(blend(cHaze, cAccent2, 0.22), blend(cBg, cDeep, 0.5 * uDark), smoothstep(-0.2, 0.75, length(p - at(0.62, 0.4))));
  float veil = fbm2(p * 1.4 + pick2(2.0) * 9.0);
  col = shine(col, blend(cAccent, cAccent2, 0.5), 0.1 * smoothstep(0.35, 0.9, veil));
  // From far and blurred to near and sharp, then two out of focus lights close to the lens.
  float tilt = 0.17;
  for (float i = 0.0; i < 6.0; i++) {
    float blur = i < 4.0 ? mix(0.052, 0.012, i / 3.0) : (i == 4.0 ? 0.0 : 0.13);
    float y = i < 4.0 ? mix(-0.3, 0.32, fract(i * 0.62 + 0.1)) : (i == 4.0 ? 0.2 : -0.2);
    float angle = tilt * (i == 5.0 ? -1.4 : 1.0 - 0.25 * i) * (mod(i, 2.0) < 0.5 ? 1.0 : -0.7);
    vec2 q = rot(angle) * (p - vec2(0.0, y)) + parallax(i == 5.0 ? 2.0 : 0.2 + i * 0.25);
    col = garland(col, q, i, blur, t);
  }
  return col;
}`,
};
