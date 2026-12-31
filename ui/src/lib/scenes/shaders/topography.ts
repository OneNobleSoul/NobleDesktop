import type { SceneSource } from '../types';

export const topography: SceneSource = {
  name: { de: 'Höhenlinien', en: 'Contour lines' },
  tags: ['abstract', 'tech'],
  glsl: `
const float LEVELS = 26.0;

float height(vec2 q, float t) {
  vec2 s = q + pick2(1.0) * 30.0;
  float h = noise(s * 1.7 + vec2(t * 0.0035, 0.0)) * 0.5 + noise(s * 3.6 - vec2(0.0, t * 0.0045)) * 0.2 + noise(s * 8.0) * 0.055;
  vec2 o = q - at(0.69, 0.56);
  o.x -= 0.12 * o.y;
  return h * 0.72 + 0.52 * exp(-dot(o, o) * 9.0) + 0.1 * exp(-dot(o, o) * 70.0);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.4);
  float h = height(q, t);
  const vec2 E = vec2(0.004, 0.0);
  vec2 g = vec2(height(q + E, t) - h, height(q + E.yx, t) - h) / E.x;
  float step1 = floor(h * LEVELS) / LEVELS;

  // Layers of paper: every level is a touch lighter and catches light from the upper left.
  vec3 col = blend(blend(cBg, cDeep, 0.3 * uDark), blend(cHaze, cAccent, 0.32), smoothstep(0.2, 1.0, step1) * 0.85);
  col = blend(col, cAccent2, 0.12 * smoothstep(0.34, 0.2, step1));
  float relief = dot(normalize(vec3(-g * 0.42, 1.0)), normalize(vec3(-0.6, 0.6, 0.55)));
  col = blend(col, relief > 0.55 ? cGlow : cDeep, abs(relief - 0.55) * 0.34);

  // Lines keep the same width everywhere because the slope is divided out.
  float slope = max(length(g) * LEVELS, 0.35);
  float level = h * LEVELS;
  float thin = abs(fract(level + 0.5) - 0.5) / slope;
  float bold = abs(fract(level / 5.0 + 0.5) - 0.5) * 5.0 / slope;
  vec3 pen = blend(cAccent, cAccent2, smoothstep(0.75, 0.3, h));
  col = blend(col, pen, line(thin, 0.0007) * 0.5);
  col = blend(col, pen, line(bold, 0.0014) * 0.92);

  // Grid of the map sheet with crosses at the corners.
  vec2 c = abs(fract(p / 0.25 + 0.5) - 0.5) * 0.25;
  float cross1 = max(line(c.x, 0.0006) * step(c.y, 0.009), line(c.y, 0.0006) * step(c.x, 0.009));
  col = blend(col, cText, cross1 * 0.55);

  // A dashed trail climbs to the summit mark.
  vec2 peak = at(0.69, 0.56) - parallax(0.4);
  vec2 a = at(0.37, 0.08), walk = p + 0.02 * vec2(sin(p.y * 21.0), sin(p.x * 17.0));
  float trail = 1.0, run = 0.0, dash = 0.0;
  for (float i = 1.0; i <= 9.0; i++) {
    float k = i / 9.0;
    vec2 b = mix(at(0.37, 0.08), peak, k) + vec2(0.1, -0.07) * sin(k * PI * 2.0) * (1.0 - k * 0.6);
    float d = segment(i == 9.0 ? mix(walk, p, 0.7) : walk, a, b);
    if (d < trail) {
      trail = d;
      dash = run + dot(walk - a, normalize(b - a));
    }
    run += length(b - a);
    a = b;
  }
  vec3 mark = mix(blend(cText, cAccent2, 0.35), blend(cGlow, cAccent2, 0.1), uDark);
  col = blend(col, mark, line(trail, 0.0015) * step(fract(dash * 46.0), 0.58) * step(0.03, length(p - peak)));
  float ring = length(p - peak);
  col = blend(col, mark, line(ring - 0.017, 0.0012) + fill(ring - 0.0055));
  float pulse = fract(t * 0.09);
  return blend(col, mark, line(ring - 0.017 - pulse * 0.05, 0.0007) * (1.0 - pulse) * 0.7);
}`,
};
