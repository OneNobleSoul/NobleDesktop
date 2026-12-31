import type { SceneSource } from '../types';

export const hexGrid: SceneSource = {
  name: { de: 'Sechsecke', en: 'Hexagons' },
  tags: ['tech', 'abstract'],
  glsl: `
const vec2 HEX = vec2(1.0, 1.7320508);

float height(vec2 id, float t) {
  vec2 c = id * 0.105;
  float swell = sin(c.x * 3.4 + c.y * 1.7 - t * 0.16) * 0.5 + 0.5;
  return 0.55 * swell * swell + 0.45 * noise(c * 5.2 + pick2(1.0) * 40.0 + t * 0.02);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  // A slight tilt gives the wall some depth towards the right.
  vec2 q = p + parallax(0.5);
  q = rot(0.13) * q / (1.0 - 0.16 * q.x) + pick2(2.0);
  vec2 s = q / 0.105;
  vec4 c = floor(vec4(s, s - vec2(0.5, 0.8660254)) / HEX.xyxy) + 0.5;
  vec4 h4 = vec4(s - c.xy * HEX, s - (c.zw + 0.5) * HEX);
  bool first = dot(h4.xy, h4.xy) < dot(h4.zw, h4.zw);
  vec2 f = first ? h4.xy : h4.zw;
  vec2 id = first ? c.xy * HEX : (c.zw + 0.5) * HEX;

  // Nearest of the six sides: distance and outward direction.
  vec2 a = abs(f);
  float slant = dot(a, vec2(0.5, 0.8660254));
  bool upright = a.x > slant;
  vec2 dir = (upright ? vec2(1.0, 0.0) : vec2(0.5, 0.8660254)) * sign(f + 1e-5);
  if (upright) dir.y = 0.0;
  float edge = 0.5 - max(a.x, slant);

  float mine = height(id, t);
  float other = height(id + dir, t);
  float shown = smoothstep(0.022, 0.034, edge);
  float bevel = smoothstep(0.085, 0.03, edge);

  vec3 low = mix(blend(cHaze, cAccent2, 0.2), blend(cBg, cDeep, 0.45), uDark);
  vec3 high = mix(blend(cSurface, vec3(1.0), 0.5), blend(cHaze, cSurface, 0.35), uDark);
  vec3 col = blend(low, high, mine);
  // Tops lean a little, so each one catches the light differently.
  vec2 lean = hash2(id * 7.0) - 0.5;
  col = blend(col, cGlow, 0.1 * sat(0.5 + dot(f, vec2(-0.6, 0.8)) + lean.x));
  vec2 sun = normalize(vec2(-0.55, 0.83));
  float facing = dot(dir, sun);
  col = blend(col, facing > 0.0 ? cGlow : cDeep, bevel * abs(facing) * mix(0.55, 0.34, uDark) * (facing > 0.0 ? 1.0 : mix(0.35, 1.0, uDark)));
  // Higher neighbours throw a shadow over the edge.
  float drop = sat((other - mine) * 2.2) * sat(0.4 + facing);
  // It fades out towards the corners, where the next side takes over.
  float third = abs(dot(a, vec2(0.5, -0.8660254)));
  float corner = max(a.x, slant) - max(min(a.x, slant), third);
  col = blend(col, cDeep, drop * smoothstep(0.3, 0.0, edge) * smoothstep(0.0, 0.16, corner) * mix(0.36, 0.75, uDark));

  // Some cells glow and slowly hand their light on. They gather on the right.
  vec2 heart = at(0.72, 0.52);
  vec2 away = id * 0.105 - rot(0.13) * heart / (1.0 - 0.16 * heart.x) - pick2(2.0);
  float focus = exp(-dot(away, away) * 4.5);
  float turn = hash(id * 3.0) * 60.0 + t * 0.045;
  float alive = step(0.93 - 0.42 * focus, hash(id * 5.0 + floor(turn))) * smoothstep(0.0, 0.18, fract(turn)) * smoothstep(1.0, 0.7, fract(turn));
  vec3 lamp = hash(id * 11.0) < 0.68 ? cAccent : cAccent2;
  float inner = smoothstep(0.02, 0.2, edge);
  col = blend(col, blend(lamp, cGlow, 0.3 * inner), alive * mix(0.82, 0.86, uDark) * (0.72 + 0.28 * inner));
  vec3 gap = mix(blend(cDeep, cHaze, 0.55), cDeep, uDark);
  col = mix(gap, col, shown);
  // Light leaks into the joints around a lit cell.
  col = shine(col, lamp, alive * (1.0 - shown) * 0.7);
  col = shine(col, cAccent, 0.09 * exp(-dot(p - heart, p - heart) * 4.5));
  return blend(col, mix(cBg, cDeep, uDark), 0.55 * smoothstep(0.35, 1.15, length(p - at(0.68, 0.5))));
}`,
};
