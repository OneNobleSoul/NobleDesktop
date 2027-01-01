import type { SceneSource } from '../types';

export const planet: SceneSource = {
  name: { de: 'Ringplanet', en: 'Ringed planet' },
  tags: ['space', 'dark'],
  glsl: `
const float RADIUS = 0.27;
const float TILT = 0.36;

// Brightness of the rings at a distance from the centre, 0 outside and in the gaps.
float rings(float r) {
  float k = (r - RADIUS * 1.32) / (RADIUS * 1.05);
  if (k < 0.0 || k > 1.0) return 0.0;
  float fine = 0.55 + 0.45 * noise1(k * 46.0 + 3.0) + 0.22 * (noise1(k * 150.0) - 0.5);
  float gap = smoothstep(0.0, 0.012, abs(k - 0.63) - 0.028);
  return fine * gap * smoothstep(0.0, 0.05, k) * smoothstep(1.0, 0.9, k) * mix(0.55, 1.0, smoothstep(0.1, 0.45, k));
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec3 ink = mix(blend(cAccent2, cText, 0.35), vec3(1.0), uDark);
  vec2 far = p + parallax(0.15);
  vec3 col = blend(cBg, cDeep, 0.6 * uDark);
  float cloud = fbm4(far * vec2(1.3, 1.8) * rot(0.5) + pick2(1.0) * 20.0);
  col = blend(col, blend(cHaze, cAccent2, 0.25), 0.72 * smoothstep(0.42, 0.8, cloud) * smoothstep(1.3, 0.1, length(p - vec2(-0.2, 0.15))));
  col = shine(col, ink, stars(far, 16.0, 0.42) + 0.6 * stars(far * rot(0.9), 34.0, 0.4) * (0.4 + cloud));

  vec2 c = at(0.66, 0.5);
  vec2 q = rot(-0.36) * (p + parallax(0.8) - c);
  vec3 sun = normalize(vec3(-0.72, 0.42, 0.5));
  float d = length(q);

  // Position in the ring plane. The half with y below zero runs in front of the planet.
  vec2 plane = vec2(q.x, q.y / TILT);
  float r = length(plane);
  float ring = rings(r);
  // The planet throws its shadow across the far side of the rings.
  vec2 s2 = normalize(vec2(sun.x, sun.z / 0.6));
  float behind = dot(plane, -s2);
  float shadow = smoothstep(RADIUS * 1.02, RADIUS * 0.94, abs(dot(plane, vec2(-s2.y, s2.x)))) * step(0.0, behind);
  vec3 band = blend(blend(cAccent2, cGlow, 0.35), blend(cAccent, cGlow, 0.4), noise1(r * 34.0));
  band = mix(blend(band, cDeep, 0.25), band, uDark);
  float lit = ring * (1.0 - 0.93 * shadow);

  float dense = mix(0.88, 0.8, uDark);
  if (q.y > 0.0) col = blend(col, band, lit * dense);
  if (q.y > 0.0) col = blend(col, cDeep, 0.5 * ring * shadow);

  float air = d - RADIUS;
  if (air < 0.004) {
    vec3 n = vec3(q, sqrt(max(RADIUS * RADIUS - d * d, 0.0))) / RADIUS;
    // Bands of clouds that shear past each other, with one long lived storm.
    float lat = n.y * 1.2 + 0.26 * n.z;
    float lon = atan(n.x, n.z) + t * 0.006;
    float shear = noise1(lat * 9.0 + 2.0) * 1.6;
    float curl = fbm3(vec2(lon * 2.6 + shear + t * 0.002 * sin(lat * 9.0), lat * 9.0));
    vec2 eye = vec2(mod(lon + 0.35, TAU) - 1.1, lat + 0.24) * vec2(0.9, 2.3);
    float storm = exp(-dot(eye, eye) * 26.0);
    float v = lat * 7.5 + (curl - 0.5) * 1.5 + storm * 1.6;
    float bands = noise1(v) * 0.65 + noise1(v * 2.7 + 4.0) * 0.35;
    vec3 face = blend(cAccent2, cAccent, smoothstep(0.25, 0.75, bands));
    face = blend(face, cGlow, 0.5 * smoothstep(0.55, 0.9, noise1(v * 1.7 + 9.0)));
    face = blend(face, cDeep, 0.28 * smoothstep(0.5, 0.2, curl));
    face = blend(face, blend(cAccent, cGlow, 0.3), 0.7 * storm);
    float light = dot(n, sun);
    float day = smoothstep(-0.14, 0.75, light);
    vec3 night = mix(blend(blend(cAccent2, cDeep, 0.72), cHaze, 0.25), cDeep, uDark);
    vec3 globe = blend(night, face, day);
    // Shadow of the rings on the globe.
    float fall = (n.y * sun.z - n.z * sun.y * 0.4) / max(sun.y, 0.2) * 0.9;
    float sr = RADIUS * (1.32 + 1.05 * sat(0.5 + fall * 0.9));
    globe = blend(globe, night, 0.55 * rings(sr) * smoothstep(0.02, 0.22, n.y) * smoothstep(0.62, 0.3, n.y) * day);
    float rim = pow(1.0 - n.z, 3.0);
    globe = shine(globe, blend(cAccent, cGlow, 0.45), rim * smoothstep(-0.25, 0.6, light) * 0.62);
    col = mix(col, globe, fill(air));
  }
  col = shine(col, blend(cAccent, cAccent2, 0.35), exp(-max(air, 0.0) * 34.0) * step(0.0, air) * 0.55 * smoothstep(-0.5, 0.9, dot(q / max(d, 1e-3), sun.xy)));

  if (q.y <= 0.0) {
    col = blend(col, band, lit * dense);
    if (d > RADIUS) col = blend(col, cDeep, 0.5 * ring * shadow);
  }

  // A small moon circles in front of the stars.
  float way = t * 0.012 + 2.4;
  vec2 m = p + parallax(0.95) - c - vec2(cos(way) * 0.74, 0.27 + sin(way) * 0.12);
  float md = length(m) / 0.034;
  vec3 mn = vec3(m / 0.034, sqrt(max(1.0 - md * md, 0.0)));
  float craters = noise(mn.xy * 3.4 + 7.0) * 0.6 + noise(mn.xy * 8.0) * 0.4;
  vec3 moon = blend(mix(blend(cHaze, cDeep, 0.4), cDeep, uDark), blend(cMuted, cGlow, 0.45 + 0.4 * (craters - 0.5)), smoothstep(-0.08, 0.7, dot(mn, sun)));
  return mix(col, moon, fill((md - 1.0) * 0.034));
}`,
};
