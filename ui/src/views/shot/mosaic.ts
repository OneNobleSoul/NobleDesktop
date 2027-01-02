// Pixelating without a way back. A real mosaic is a fixed function of what lies below it: whoever knows font and
// size pixelates candidates the same way and compares, letter by letter. So these tiles know nothing of the
// picture but two rough colours, and how they mix is chance.
import { channels, mixRgb, toRgb } from '$lib/glass/color';
import type { Area } from './marks';

/** A colour needs this share of the area to count, or a single bright pixel would show. */
const SHARE = 0.01;
/** Colours closer than this would look like one plain area, and not like something that was hidden. */
const NEAR = 8;

/**
 * The most frequent colour and the one that differs most from it, with 8 steps for red, green and blue. Letters
 * are smoothed, so with finer steps their colour would never have its share. `pixels` as a canvas returns them.
 */
export function roughColors(pixels: Uint8ClampedArray): [string, string] {
  const counts = new Map<number, number>();
  for (let i = 0; i < pixels.length; i += 4) {
    const key = ((pixels[i]! >> 5) << 6) | ((pixels[i + 1]! >> 5) << 3) | (pixels[i + 2]! >> 5);
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  const parts = (key: number) => [key >> 6, (key >> 3) & 7, key & 7] as const;
  const [main] = [...counts].reduce((a, b) => (b[1] > a[1] ? b : a), [0, 0]);
  const distance = (key: number) => parts(key).reduce((sum, part, i) => sum + (part - parts(main)[i]!) ** 2, 0);
  const frequent = [...counts].filter(([, count]) => count >= (pixels.length / 4) * SHARE).map(([key]) => key);
  const other = frequent.reduce((a, b) => (distance(b) > distance(a) ? b : a), main);
  const isBright = parts(main).reduce((sum, part) => sum + part, 0) > 10;
  const second = distance(other) >= NEAR ? parts(other) : parts(main).map((part) => Math.min(7, Math.max(0, part + (isBright ? -3 : 3))));
  const hex = (color: readonly number[]) => `#${color.map((part) => Math.round((part * 255) / 7).toString(16).padStart(2, '0')).join('')}`;
  return [hex(parts(main)), hex(second)];
}

/** Large enough that the tiles never look like letters. */
export const tileSize = ({ w, h }: Area, scale: number): number => Math.max(Math.round(12 * scale), Math.round(Math.min(w, h) / 6));

/** Small generator with a good spread, so the same mark always looks the same. */
function chance(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), state | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
  };
}

/** Covers the area without a gap. */
export function tiles(area: Area, tile: number, colors: readonly [string, string], seed: number): (Area & { color: string })[] {
  const next = chance(seed);
  const [a, b] = [toRgb(colors[0]), toRgb(colors[1])];
  const list: (Area & { color: string })[] = [];
  for (let y = 0; y < area.h; y += tile) {
    for (let x = 0; x < area.w; x += tile) {
      const color = `rgb(${channels(mixRgb(a, b, next()))})`;
      list.push({ x: area.x + x, y: area.y + y, w: Math.min(tile, area.w - x), h: Math.min(tile, area.h - y), color });
    }
  }
  return list;
}
