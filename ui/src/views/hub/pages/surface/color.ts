import { contrast, parseHex } from '$lib/theme';
import type { Palette, Scheme } from '$lib/types';

export interface Hsl { h: number; s: number; l: number }

const clamp = (v: number, min = 0, max = 1) => Math.min(max, Math.max(min, v));

export function toHsl(hex: string): Hsl {
  const [r, g, b] = parseHex(hex).map((v) => v / 255) as [number, number, number];
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return { h: 0, s: 0, l };
  const s = d / (1 - Math.abs(2 * l - 1));
  const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return { h: h * 60, s, l };
}

export function toHex({ h, s, l }: Hsl): string {
  const a = clamp(s) * Math.min(clamp(l), 1 - clamp(l));
  const channel = (n: number) => {
    const k = (n + (((h % 360) + 360) % 360) / 30) % 12;
    return Math.round(255 * (clamp(l) - a * Math.max(-1, Math.min(k - 3, 9 - k, 1)))).toString(16).padStart(2, '0');
  };
  return `#${channel(0)}${channel(8)}${channel(4)}`;
}

/** Moves the lightness of `color` just far enough away from `ground` to reach the contrast. */
export function withContrast(color: string, ground: string, wanted: number): string {
  if (contrast(color, ground) >= wanted) return color;
  const base = toHsl(color);
  const up = contrast('#ffffff', ground) >= contrast('#000000', ground);
  for (let l = base.l; l >= 0 && l <= 1; l += up ? 0.01 : -0.01) {
    const next = toHex({ ...base, l });
    if (contrast(next, ground) >= wanted) return next;
  }
  return up ? '#ffffff' : '#000000';
}

export type ContrastProblem = 'text' | 'muted' | 'accent';

const WANTED: Record<ContrastProblem, number> = { text: 4.5, muted: 4.5, accent: 3 };

/** Colours that are hard to read on the surface. Limits follow WCAG 2 AA. */
export function contrastProblems(p: Palette): { id: ContrastProblem; ratio: number }[] {
  return (['text', 'muted', 'accent'] as const).map((id) => ({ id, ratio: Math.min(contrast(p[id], p.surface), contrast(p[id], p.bg)) })).filter((x) => x.ratio < WANTED[x.id]);
}

/** Same palette with every problem solved. */
export function readable(p: Palette): Palette {
  const fix = (id: ContrastProblem) => withContrast(withContrast(p[id], p.surface, WANTED[id]), p.bg, WANTED[id]);
  return { ...p, text: fix('text'), muted: fix('muted'), accent: fix('accent') };
}

/** Complete palette from two colours. The grounds take a hint of the main hue. */
export function paletteFrom(accent: string, accent2: string, scheme: Scheme, ground = accent): Palette {
  const { h, s } = toHsl(ground);
  const tint = (max: number) => Math.min(s, max);
  const strong = (hex: string) => {
    const c = toHsl(hex);
    return toHex({ h: c.h, s: Math.max(c.s, 0.35), l: scheme === 'dark' ? clamp(c.l, 0.6, 0.8) : clamp(c.l, 0.3, 0.45) });
  };
  const base = scheme === 'dark'
    ? { bg: { h, s: tint(0.42), l: 0.07 }, surface: { h, s: tint(0.34), l: 0.13 }, text: { h, s: tint(0.3), l: 0.95 }, muted: { h, s: tint(0.18), l: 0.68 } }
    : { bg: { h, s: tint(0.4), l: 0.94 }, surface: { h, s: tint(0.5), l: 0.985 }, text: { h, s: tint(0.35), l: 0.12 }, muted: { h, s: tint(0.16), l: 0.38 } };
  return readable({ scheme, bg: toHex(base.bg), surface: toHex(base.surface), text: toHex(base.text), muted: toHex(base.muted), accent: strong(accent), accent2: strong(accent2) });
}

/** The two most telling colours of a picture. Expects RGBA pixels of a small version. */
export function mainColors(pixels: Uint8ClampedArray): { accent: string; accent2: string; ground: string; scheme: Scheme } {
  const bins = new Map<number, { r: number; g: number; b: number; n: number }>();
  let light = 0;
  let count = 0;
  for (let i = 0; i + 3 < pixels.length; i += 4) {
    if (pixels[i + 3]! < 128) continue;
    const [r, g, b] = [pixels[i]!, pixels[i + 1]!, pixels[i + 2]!];
    light += 0.299 * r + 0.587 * g + 0.114 * b;
    count++;
    const key = ((r >> 4) << 8) | ((g >> 4) << 4) | (b >> 4);
    const bin = bins.get(key) ?? { r: 0, g: 0, b: 0, n: 0 };
    bin.r += r; bin.g += g; bin.b += b; bin.n++;
    bins.set(key, bin);
  }
  const hex = (v: number) => Math.round(v).toString(16).padStart(2, '0');
  const colors = [...bins.values()].map((c) => {
    const color = `#${hex(c.r / c.n)}${hex(c.g / c.n)}${hex(c.b / c.n)}`;
    return { color, n: c.n, ...toHsl(color) };
  });
  const scheme: Scheme = count && light / count > 140 ? 'light' : 'dark';
  // Colourful areas count more than large grey ones.
  const vivid = colors.map((c) => ({ ...c, score: Math.sqrt(c.n) * c.s * (1 - Math.abs(2 * c.l - 1)) })).sort((a, b) => b.score - a.score);
  const first = vivid[0];
  if (!first || first.score < 0.05) return { accent: '#8f9bb3', accent2: '#b39f8f', ground: '#8f9bb3', scheme };
  const away = (h: number) => Math.min(Math.abs(h - first.h), 360 - Math.abs(h - first.h));
  const second = vivid.find((c) => away(c.h) > 40 && c.score > first.score * 0.08);
  const ground = colors.reduce((a, b) => (b.n > a.n ? b : a));
  return { accent: first.color, accent2: second?.color ?? toHex({ h: first.h + 50, s: first.s, l: first.l }), ground: ground.color, scheme };
}
