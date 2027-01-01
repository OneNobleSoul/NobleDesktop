import type { SceneSource } from '../types';

export const underwater: SceneSource = {
  name: { de: 'Unter Wasser', en: 'Underwater' },
  tags: ['nature', 'calm', 'dark'],
  still: 1115,
  glsl: `
// Side view of a humpback whale. The nose points to the left. Returns the distance, zw: position on the body.
vec4 whale(vec2 q, float beat) {
  float u = q.x + 0.5;
  float swim = 0.05 * sin(beat - u * 2.6) * u * u + 0.012 * sin(beat);
  float v = q.y - swim;
  float k = sat(u);
  float upper = 0.092 * pow(k, 0.42) * pow(1.0 - k, 0.78) * 1.9;
  float lower = 0.125 * pow(k, 0.34) * pow(1.0 - k, 1.25) * 2.0;
  float d = max(v > 0.0 ? v - upper - 0.004 : -v - lower - 0.004, max(-u, u - 1.0)) * 0.75;
  // Small fin on the back.
  vec2 f = vec2(u - 0.7, v - 0.05);
  d = min(d, max(max(-f.x - 0.05 + f.y * 1.9, f.x - 0.02), -f.y) * 0.6);
  // Tail flukes, seen a little from above.
  vec2 tail = vec2(u - 1.0, q.y - 0.05 * sin(beat - 2.6) - 0.012 * sin(beat));
  tail = rot(-0.5 * cos(beat - 2.6)) * tail;
  float fluke = max(abs(tail.x - 0.035 - abs(tail.y) * 0.55) - 0.034 * (1.0 - abs(tail.y) * 7.2), abs(tail.y) - 0.135);
  d = smin(d, fluke * 0.8, 0.03);
  // Long flipper that hangs down and strokes slowly.
  vec2 o = rot(-0.95 + 0.28 * sin(beat * 0.5)) * vec2(u - 0.3, v + 0.06);
  float flipper = length(vec2(max(abs(o.x - 0.12) - 0.1, 0.0), o.y + 0.25 * o.x * o.x * 4.0 * 0.2)) - 0.021 * (1.0 - o.x * 2.0);
  return vec4(min(d, flipper), v / max(v > 0.0 ? upper : lower, 0.01), u, flipper);
}

vec3 scene(vec2 uv, vec2 p, float t) {
  vec2 lamp = at(0.6, 1.12) + parallax(0.2);
  vec2 r = p - lamp;
  float d = length(r * vec2(0.75, 1.0));
  vec3 light = blend(cAccent, cGlow, mix(0.75, 0.42, uDark));
  vec3 mid = blend(blend(cAccent, cAccent2, 0.5), cBg, mix(0.5, 0.42, uDark));
  vec3 col = blend(mid, mix(blend(cAccent, cHaze, 0.35), cDeep, uDark), smoothstep(0.3, 1.45, d));
  col = blend(col, light, 0.72 * exp(-d * 2.6));

  // Rays start at the surface and sway.
  float a = atan(r.x, -r.y);
  float rays = noise(vec2(a * 7.0 + 0.35 * sin(t * 0.09), t * 0.045)) * 0.6 + noise(vec2(a * 19.0 - t * 0.02, t * 0.07 + 8.0)) * 0.4;
  float beam = smoothstep(0.35, 1.05, rays) * exp(-d * 1.5) * smoothstep(1.5, 0.5, abs(a));
  col = shine(col, light, beam * mix(0.6, 0.52, uDark));
  // Bright net of the waves right below the surface.
  float up = uv.y - 0.8;
  if (up > 0.0) {
    vec2 s = vec2(p.x * 4.0, 0.0) / (0.35 + (0.2 - up) * 5.0) * 1.6 + vec2(0.0, 1.0 / (0.12 + up));
    float net = 1.0 - abs(noise(s + t * 0.12) - noise(s * 1.3 - t * 0.1 + 6.0)) * 3.4;
    col = shine(col, cGlow, pow(sat(net), 5.0) * smoothstep(0.0, 0.2, up) * 0.6);
  }

  // Sea floor with kelp in the corners.
  vec2 q = p + parallax(0.5);
  float bed = -0.44 + 0.07 * ridge(q.x * 1.8 + pick(4.0) * 20.0) + 0.05 * pow(abs(q.x) / aspect * 2.0, 3.0);
  vec3 deep = mix(blend(cAccent, cDeep, 0.72), cDeep, uDark);
  col = blend(col, blend(deep, mid, 0.35), 0.8 * smoothstep(0.12, -0.05, q.y - bed));

  // A whale crosses the picture in about four minutes and then turns up again.
  float lane = mod(t * 0.0085 + 0.32, 2.2) / 2.2;
  vec2 w = p + parallax(0.7) - vec2((0.5 - lane) * (aspect + 1.5), 0.05 + 0.05 * sin(t * 0.045));
  w = rot(0.07 * sin(t * 0.045 + 1.2)) * w / 0.62;
  if (abs(w.x) < 0.8 && abs(w.y) < 0.5) {
    vec4 body = whale(w, t * 0.55);
    vec3 skin = blend(deep, mid, 0.22 + 0.42 * smoothstep(-0.2, 0.9, body.y));
    skin = shine(skin, light, 0.3 * smoothstep(0.5, 1.0, body.y) * (0.6 + beam));
    // Light throat with grooves.
    float throat = smoothstep(-0.25, -0.5, body.y) * smoothstep(0.52, 0.3, body.z) * step(0.0, body.w);
    skin = blend(skin, blend(mid, light, 0.35), throat * (0.55 + 0.25 * sin(body.y * 38.0)));
    skin = mix(skin, light, 0.7 * smoothstep(0.0045, 0.0025, length(w - vec2(-0.36, -0.012))));
    col = mix(col, blend(skin, mid, 0.25), smoothstep(0.004, -0.004, body.x));
  }

  // A small school of fish follows on its own way.
  vec2 school = p + parallax(0.9) - vec2(sin(t * 0.021 + 2.0) * 0.45 * aspect, -0.2 + 0.05 * sin(t * 0.05));
  float way = cos(t * 0.021 + 2.0) > 0.0 ? 1.0 : -1.0;
  for (float i = 0.0; i < 9.0; i++) {
    vec3 h = hash3(vec2(i, 5.0));
    vec2 f = school - (h.xy - 0.5) * vec2(0.36, 0.13) - 0.008 * vec2(sin(t * 0.7 + i * 2.0), cos(t * 0.5 + i));
    f.x *= way;
    f /= 0.014 + 0.007 * h.z;
    f.y += 0.12 * sin(t * 5.0 + i * 3.0 - f.x * 2.0) * sat(0.4 - f.x);
    float fish = min(length(f * vec2(0.62, 1.7)) - 0.62, max(abs(f.y) + 0.0 - (-f.x - 0.75) * 0.8, -f.x - 1.55));
    col = mix(col, blend(blend(deep, mid, 0.2), light, 0.35 * smoothstep(-0.1, 0.4, f.y)), smoothstep(0.08, -0.08, fish) * 0.9);
  }

  float kelp = 0.0;
  for (float i = 0.0; i < 9.0; i++) {
    float side = mod(i, 2.0) < 0.5 ? -1.0 : 1.0;
    float x0 = side * aspect * (0.5 - 0.045 * i * (0.6 + 0.6 * hash1(i + 2.0)) * 0.55);
    float tall = 0.2 + 0.32 * hash1(i * 3.0 + 1.0) - 0.022 * i;
    vec2 k = p + parallax(1.3) - vec2(x0, -0.52);
    float s = sat(k.y / tall);
    float bend = 0.045 * sin(k.y * 7.0 - t * 0.4 + i * 2.0) * s + 0.03 * sin(t * 0.17 + i) * s;
    float leaf = 0.008 * (1.0 - s) + 0.011 * abs(sin(k.y * 34.0 + i)) * (1.0 - s * 0.7);
    kelp = max(kelp, smoothstep(0.003, -0.003, abs(k.x - bend) - leaf) * step(k.y, tall));
  }
  col = blend(col, deep, kelp * 0.94);

  // Drifting particles.
  vec2 g = (p + parallax(1.0)) * 13.0 + vec2(sin(t * 0.05) * 0.8, -t * 0.12);
  vec3 h = hash3(floor(g));
  float mote = smoothstep(0.05, 0.0, length(fract(g) - 0.2 - h.xy * 0.6)) * step(0.6, h.z);
  return shine(col, light, mote * 0.4);
}`,
};
