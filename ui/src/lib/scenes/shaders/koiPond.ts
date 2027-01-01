import type { SceneSource } from '../types';

export const koiPond: SceneSource = {
  name: { de: 'Koiteich', en: 'Koi pond' },
  tags: ['nature', 'calm'],
  glsl: `
// One koi, looking along +x. Colour with coverage in w.
vec4 koi(vec2 q, float size, float bend, float beat, float id, float t) {
  q /= size;
  // Straighten the body: the curve of the path and the stroke of the tail.
  float along = sat((0.5 - q.x) * 1.0);
  q.y -= bend * q.x * q.x + 0.055 * sin(beat + q.x * 5.2) * along * (0.35 + along);
  if (abs(q.x) > 0.95 || abs(q.y) > 0.5) return vec4(0.0);
  float u = q.x;
  float half1 = 0.125 * sqrt(sat((0.52 - u) * 5.2)) * smoothstep(-0.62, 0.12, u) + 0.012;
  float body = max(abs(q.y) - half1, max(u - 0.52, -u - 0.5));
  // Tail fin and the two side fins are thin and let the water shine through.
  float back = -u - 0.42;
  float tail = max(abs(q.y - 0.03 * sin(beat - 2.4)) - 0.03 - back * 0.42 + 0.1 * smoothstep(0.22, 0.4, back) * (1.0 - smoothstep(0.0, 0.12, abs(q.y))), max(-back, back - 0.36));
  vec2 f = vec2(u - 0.2, abs(q.y) - 0.1);
  f = rot(0.75 + 0.18 * sin(beat * 0.5)) * f;
  float fin = length(vec2(f.x * 1.7, max(abs(f.y - 0.075) - 0.05, 0.0) * 1.2)) - 0.045 - 0.12 * f.y;
  float soft = px / size * 1.2 + 0.004;
  float thin = max(smoothstep(soft, -soft, tail), smoothstep(soft, -soft, fin)) * 0.62;
  float solid = smoothstep(soft, -soft, body);

  vec3 h = hash3(vec2(id, 7.0));
  vec3 white = mix(blend(cGlow, vec3(1.0), 0.4), blend(cText, cGlow, 0.35), uDark);
  vec3 paint = h.x < 0.62 ? cPetal : cLeaf;
  vec3 base = h.y < 0.72 ? white : blend(paint, white, 0.25);
  float spots = noise(q * vec2(4.2, 6.5) + h.xy * 40.0);
  float mark = smoothstep(0.5, 0.56, spots + 0.1 * smoothstep(0.2, 0.42, u));
  vec3 skin = blend(base, h.y < 0.72 ? paint : white, mark);
  skin = blend(skin, cDeep, 0.75 * smoothstep(0.66, 0.7, noise(q * vec2(7.0, 10.0) + h.zx * 30.0)) * step(0.5, h.z));
  float round1 = q.y / half1;
  skin = blend(skin, cDeep, 0.42 * round1 * round1);
  skin = blend(skin, white, 0.35 * smoothstep(0.018, 0.0, abs(q.y)) * smoothstep(0.42, 0.1, u) * smoothstep(-0.45, -0.1, u));
  float eye = length(vec2(u - 0.42, abs(q.y) - 0.066)) - 0.013;
  skin = mix(skin, cDeep, smoothstep(soft, -soft, eye));
  vec3 veil = blend(blend(base, paint, 0.35), white, 0.3 + 0.3 * sin(atan(q.y, back + 0.1) * 34.0));
  vec3 col = mix(veil, skin, solid);
  return vec4(col, max(thin, solid));
}

// Position and heading of a fish on its loop through the pond. curve: how far it turns in half a second.
vec4 path(float i, float t, out float curve) {
  vec3 h = hash3(vec2(i * 3.0 + 1.0, pick(4.0) * 30.0));
  float speed = (h.x < 0.5 ? 1.0 : -1.0) * (0.055 + 0.03 * h.y);
  float way = t * speed + i * 2.4;
  vec2 c = vec2((0.1 + 0.18 * (h.z - 0.5)) * aspect, 0.14 * (h.y - 0.5));
  vec2 r = vec2(mix(0.2, 0.36, h.x) * aspect, mix(0.17, 0.33, h.z));
  vec2 a = vec2(cos(way), sin(way));
  float b = way + 0.5 * a.y, k = 1.0 + 0.5 * a.x;
  vec2 e = vec2(cos(b), sin(b));
  // First and second derivative of the loop.
  vec2 dir = r * vec2(-a.y, e.x * k), pull = r * vec2(-a.x, -e.y * k * k - 0.5 * e.x * a.y);
  curve = (dir.x * pull.y - dir.y * pull.x) / dot(dir, dir) * speed * 0.6;
  return vec4(c + r * vec2(a.x, e.y), normalize(dir) * sign(speed));
}

vec3 scene(vec2 uv, vec2 p, float t) {
  // Slow rings run over the surface and bend everything below it.
  vec2 bendBy = vec2(0.0);
  float crest = 0.0;
  for (float i = 0.0; i < 3.0; i++) {
    float turn = floor(t / 9.0 + i / 3.0), k = fract(t / 9.0 + i / 3.0);
    vec2 c = (hash2(vec2(turn, i * 7.0 + 2.0)) - 0.5) * vec2(aspect, 1.0) * 0.9;
    float d = length(p - c);
    float ring = d - k * 0.42;
    float wave = exp(-ring * ring * 2600.0) * sin(ring * 190.0) * (1.0 - k) * (1.0 - k);
    bendBy += (p - c) / max(d, 0.02) * wave * 0.008;
    crest += wave;
  }
  vec2 swirl = vec2(noise(p * 3.2 + t * 0.05), noise(p * 3.2 - t * 0.04 + 9.0)) - 0.5;
  vec2 q = p + parallax(0.4) + swirl * 0.014 + bendBy;

  vec3 shallow = mix(blend(blend(cLeaf, cPetal, 0.12), cSurface, 0.7), blend(blend(cLeaf, cPetal, 0.12), cBg, 0.66), uDark);
  vec3 deep = mix(blend(blend(cLeaf, cPetal, 0.12), cHaze, 0.4), blend(cDeep, cLeaf, 0.08), uDark);
  float depth = fbm2(q * 1.5 + pick2(1.0) * 20.0);
  vec3 col = blend(shallow, deep, smoothstep(0.15, 1.0, length(p - at(0.62, 0.55)) + (depth - 0.5) * 0.6));
  // Round pebbles on the ground.
  vec2 g = q * 15.0, id = floor(g);
  vec3 h = hash3(id);
  float stone = length((fract(g) - 0.3 - 0.4 * h.xy) * vec2(1.0, 1.0 + 0.7 * h.z)) - 0.12 - 0.2 * h.z * h.z;
  col = blend(col, h.y < 0.6 ? deep : shallow, 0.15 * smoothstep(0.06, -0.1, stone) * step(0.45, h.x) * smoothstep(0.35, 0.7, depth));

  for (float i = 0.0; i < 7.0; i++) {
    float turn;
    vec4 way = path(i, t, turn);
    vec2 o = q - way.xy;
    vec2 local = vec2(dot(o, way.zw), dot(o, vec2(-way.w, way.z)));
    float size = mix(0.15, 0.24, hash1(i * 5.0 + 1.0));
    if (dot(local, local) > size * size * 1.4) continue;
    float bend = clamp(turn * 5.0, -0.5, 0.5);
    float beat = -t * (1.9 + hash1(i)) + i * 2.0;
    vec2 s = o - vec2(0.018, -0.026);
    float shadow = koi(vec2(dot(s, way.zw), dot(s, vec2(-way.w, way.z))), size, bend, beat, i, t).a;
    col = blend(col, blend(deep, cDeep, 0.5), 0.5 * shadow);
    vec4 fish = koi(local, size, bend, beat, i, t);
    col = blend(col, blend(fish.rgb, shallow, 0.14), fish.a);
  }

  // Net of light that the surface throws on everything below.
  vec2 v = q * 11.0 + swirl * 3.0;
  float a1 = noise(v + t * 0.13), a2 = noise(v * 1.15 - t * 0.11 + 5.0);
  float net = sat(1.0 - abs(a1 - a2) * 3.6);
  net = net * net * net * (0.35 + 0.65 * smoothstep(0.3, 0.7, depth));
  col = shine(col, blend(cGlow, cAccent, 0.2), net * mix(0.4, 0.1, uDark) * smoothstep(1.0, 0.1, length(p - at(0.62, 0.6))));

  // Lily pads around the edges, one of them carries a flower.
  for (float i = 0.0; i < 8.0; i++) {
    vec4 a = vec4[8](vec4(0.9, 0.84, 0.105, 0.6), vec4(0.985, 0.62, 0.08, 2.4), vec4(0.79, 0.965, 0.075, 4.2), vec4(0.06, 0.1, 0.12, 1.0), vec4(0.185, -0.01, 0.085, 3.6), vec4(0.94, 0.08, 0.09, 5.2), vec4(-0.01, 0.34, 0.07, 0.2), vec4(0.83, 0.71, 0.05, 1.9))[int(i)];
    vec2 c = at(a.x, a.y) + parallax(1.0) + 0.004 * vec2(sin(t * 0.21 + i * 2.0), cos(t * 0.17 + i));
    if (length(p - c) > a.z * 1.5) continue;
    vec2 o = rot(a.w + 0.05 * sin(t * 0.08 + i)) * (p - c);
    float r = length(o), an = atan(o.y, o.x);
    float notch = 0.22 * a.z * smoothstep(0.26, 0.0, abs(an));
    float rim = a.z * (1.0 + 0.018 * sin(an * 9.0 + i)) - notch * 4.4 * smoothstep(0.25, 0.0, abs(an));
    float shade = length(p - c - vec2(0.012, -0.018)) - a.z;
    col = blend(col, blend(deep, cDeep, 0.6), 0.6 * smoothstep(0.022, -0.012, shade));
    float cover = fill((r - rim) * 0.7);
    if (cover <= 0.0) continue;
    vec3 leaf = blend(blend(cLeaf, cPetal, 0.16 * hash1(i)), cDeep, mix(0.42, 0.66, uDark));
    float light = 0.5 + 0.5 * dot(o / a.z, rot(a.w) * vec2(-0.5, 0.7));
    leaf = blend(leaf, blend(cLeaf, cGlow, 0.45), 0.36 * light);
    float veins = abs(fract(an / TAU * 13.0) - 0.5) / 13.0 * TAU * r;
    leaf = blend(leaf, cGlow, 0.24 * smoothstep(0.0022, 0.0, veins) * smoothstep(a.z, a.z * 0.4, r));
    leaf = blend(leaf, cGlow, 0.3 * smoothstep(0.004, 0.0, abs(r - rim + 0.003)));
    col = mix(col, leaf, cover);
  }
  vec2 o = (p - at(0.885, 0.825) - parallax(1.0)) / 0.062;
  float fr = length(o), fa = atan(o.y, o.x);
  col = blend(col, cDeep, 0.35 * smoothstep(1.25, 0.6, length(o - vec2(0.12, -0.2))));
  for (float i = 0.0; i < 3.0 && fr < 1.1; i++) {
    float petals = 9.0 - i;
    float k = abs(fract((fa + i * 0.45) / TAU * petals) - 0.5) * 2.0;
    float edge = (1.0 - i * 0.27) * (1.0 - 0.55 * pow(1.0 - k, 1.6));
    vec3 petal = blend(blend(cPetal, cGlow, 0.35 + 0.2 * i), cGlow, sat(fr / max(edge, 0.05)) * 0.6);
    petal = blend(petal, cDeep, 0.16 * smoothstep(0.35, 0.0, k) + 0.12 * (1.0 - fr));
    col = mix(col, petal, smoothstep(0.02, -0.03, fr - edge));
  }
  col = mix(col, blend(cLeaf, cGlow, 0.5), smoothstep(0.02, -0.02, fr - 0.17));
  return shine(col, cGlow, sat(crest) * mix(0.5, 0.28, uDark));
}`,
};
