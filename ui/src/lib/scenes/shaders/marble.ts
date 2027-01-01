import type { SceneSource } from '../types';

export const marble: SceneSource = {
  name: { de: 'Marmor', en: 'Marble' },
  tags: ['abstract', 'calm', 'light'],
  glsl: `
// Distance to the lines where a stretched noise field crosses its middle, in units of the picture height.
// The sign tells the sides of a vein apart.
float veins(float along, float across) {
  float n = noise(vec2(along, across)) + 0.12 * (noise(vec2(along * 5.0, across * 2.0)) - 0.5) - 0.5;
  return n / max(length(vec2(dFdx(n), dFdy(n))) * uRes.y, 0.6);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 q = p + parallax(0.3) + pick2(1.0) * 30.0;
  // The layers of the stone run from the lower left to the upper right.
  vec2 s = rot(-0.62) * q;
  float bend = fbm3(s * vec2(0.8, 1.5)) - 0.5;
  float crumple = fbm3(s * 3.4 + bend * 2.0 + 8.0) - 0.5;
  float across = s.y * 2.3 + bend * 3.4 + crumple * 0.8;
  float cloud = fbm3(vec2(s.x * 0.7, across * 0.9) + 20.0);

  vec3 stone = mix(blend(cSurface, vec3(1.0), 0.4), blend(cBg, cDeep, 0.6), uDark);
  vec3 smoke = mix(blend(cMuted, cBg, 0.42), blend(cHaze, cMuted, 0.2), uDark);
  vec3 pale = mix(blend(cMuted, cText, 0.3), blend(cText, cMuted, 0.3), uDark);
  vec3 col = blend(stone, smoke, smoothstep(0.4, 0.85, cloud) * mix(0.75, 0.8, uDark));
  float feather = fbm3(vec2(s.x * 2.2, across * 5.5) + 40.0);
  col = blend(col, smoke, 0.5 * smoothstep(0.45, 0.8, feather));

  float side = veins(s.x * 0.55, across * 0.8 + 3.0);
  float big = abs(side);
  float presence = smoothstep(0.3, 0.7, noise(s * vec2(0.9, 1.4) + 31.0));
  // Sharp on one side, on the other side the vein fades into the stone like smoke.
  col = blend(col, smoke, (side > 0.0 ? 0.9 * exp(-big * 11.0) : 0.5 * exp(-big * 60.0)) * presence * (0.5 + feather));
  float fine = veins(s.x * 0.3 + 9.0, across * 2.6);
  float broken = smoothstep(0.42, 0.72, noise(s * vec2(2.6, 5.0) + 4.0));
  float hair = smoothstep(0.0012 + 0.003 * broken, 0.0, abs(fine)) * 0.7 + (fine > 0.0 ? 0.3 * exp(-fine * 70.0) : 0.0);
  col = blend(col, pale, hair * broken * 0.75);

  // The large veins are filled with metal in the accent colour. They swell and run out.
  float width = 0.0125 * presence * presence * (0.35 + 1.1 * noise(s * vec2(5.0, 9.0) + 12.0));
  float seam = big - width;
  float filled = fill(seam) * step(0.0006, width);
  float hammered = noise(q * 70.0) * 0.55 + noise(q * vec2(170.0, 210.0)) * 0.45;
  float sweep = p.x * 0.8 - p.y * 0.6 - 1.35 * sin(t * 0.05);
  float gleam = exp(-sweep * sweep * 7.0);
  vec3 metal = blend(blend(cAccent, cDeep, 0.42), blend(cAccent, cGlow, 0.5), smoothstep(0.2, 0.8, hammered * 0.7 + 0.3 * sat(-seam / 0.008)));
  metal = blend(metal, cGlow, 0.7 * gleam * smoothstep(0.35, 0.8, hammered));
  col = blend(col, cDeep, 0.4 * smoothstep(0.004, 0.0, seam) * step(0.0006, width));
  col = mix(col, metal, filled);

  // Polished surface: the light of a tall window glides over it.
  float pane = smoothstep(0.3, 0.12, abs(sweep)) * 0.6 + 0.4 * smoothstep(0.045, 0.02, abs(sweep - 0.4));
  return shine(col, mix(vec3(1.0), blend(cHaze, cText, 0.4), uDark), pane * mix(0.25, 0.045, uDark));
}`,
};
