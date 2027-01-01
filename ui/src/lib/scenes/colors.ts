import type { Palette } from '../types';
import { parseHex } from '../theme';

type Rgb = [number, number, number];

const toLinear = (v: number): number => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const linear = (hex: string): Rgb => parseHex(hex).map((v) => toLinear(v / 255)) as Rgb;

/** Mixes on a square root scale, which is close to how evenly the eye sees steps of light. */
export const mixColor = (a: Rgb, b: Rgb, k: number): Rgb =>
  a.map((v, i) => (Math.sqrt(v) * (1 - k) + Math.sqrt(b[i]!) * k) ** 2) as Rgb;

const WHITE: Rgb = [1, 1, 1];

/** Order of the colours in the shader, see the defines in prelude.ts. */
export const COLOR_NAMES = ['cBg', 'cSurface', 'cText', 'cMuted', 'cAccent', 'cAccent2', 'cDeep', 'cHaze', 'cGlow', 'cLeaf', 'cPetal'] as const;

/** How well a colour suits foliage: green before blue before red. */
const leafiness = ([r, g, b]: Rgb): number => g - r + 0.25 * (g - b);

/**
 * Colours of a scene in linear light. Some are derived from the palette:
 * `cDeep` for the nearest silhouettes, `cHaze` for far air, `cGlow` for the brightest light.
 * `cLeaf` and `cPetal` are the two accents, sorted so that plants do not turn out the wrong way round.
 */
export function sceneColors(p: Palette): Float32Array {
  const [bg, surface, text, muted, accent, accent2] = [p.bg, p.surface, p.text, p.muted, p.accent, p.accent2].map(linear) as [Rgb, Rgb, Rgb, Rgb, Rgb, Rgb];
  const dark = p.scheme === 'dark';
  const deep = dark ? (bg.map((v) => v * 0.3) as Rgb) : mixColor(text, accent, 0.4);
  const haze = dark ? mixColor(surface, accent2, 0.3) : mixColor(bg, accent2, 0.25);
  const glow = dark ? mixColor(accent, WHITE, 0.6) : mixColor(surface, WHITE, 0.7);
  const [leaf, petal] = leafiness(accent) > leafiness(accent2) ? [accent, accent2] : [accent2, accent];
  return new Float32Array([bg, surface, text, muted, accent, accent2, deep, haze, glow, leaf, petal].flat());
}

/** Four numbers in 0..1 from the seed. Neighbouring seeds give unrelated numbers. */
export function seedVector(seed: number): Float32Array {
  let a = (Math.trunc(seed) ^ 0x9e3779b9) >>> 0;
  return Float32Array.from({ length: 4 }, () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  });
}
