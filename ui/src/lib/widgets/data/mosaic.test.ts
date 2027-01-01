import { describe, expect, it } from 'vitest';
import { mosaic } from './mosaic';

const sizes = [[80, 80], [304, 224], [1200, 160], [120, 900]] as const;
const ratios = [1.5, 0.75, 1.5, 0.8, 1, 1.78, 0.66, 1.2, 1];

describe('mosaic', () => {
  it('fills the whole area without overlaps', () => {
    for (const [w, h] of sizes) for (let n = 1; n <= ratios.length; n++) {
      const tiles = mosaic(ratios.slice(0, n), w, h, 4);
      expect(tiles).toHaveLength(n);
      for (const t of tiles) {
        expect(Math.min(t.x, t.y)).toBeGreaterThanOrEqual(0);
        expect(Math.max(t.x + t.w, t.y + t.h)).toBeLessThanOrEqual(100.001);
        expect(Math.min(t.w, t.h)).toBeGreaterThan(0);
      }
      expect(Math.max(...tiles.map((t) => t.x + t.w))).toBeCloseTo(100);
      expect(Math.max(...tiles.map((t) => t.y + t.h))).toBeCloseTo(100);
      tiles.forEach((a, i) => tiles.slice(i + 1).forEach((b) => {
        expect(a.x + a.w <= b.x + 1e-6 || b.x + b.w <= a.x + 1e-6 || a.y + a.h <= b.y + 1e-6 || b.y + b.h <= a.y + 1e-6).toBe(true);
      }));
    }
  });
  it('follows the shape of the area', () => {
    const rows = (w: number, h: number) => new Set(mosaic([1, 1, 1, 1], w, h, 0).map((t) => Math.round(t.y))).size;
    expect([rows(400, 100), rows(200, 200), rows(100, 400)]).toEqual([1, 2, 4]);
  });
  it('survives senseless proportions', () => {
    expect(mosaic([], 100, 100, 4)).toEqual([]);
    expect(mosaic([1], 0, 100, 4)).toEqual([]);
    for (const tile of mosaic([Number.NaN, 0, 1e9, -3], 300, 200, 4)) expect(Object.values(tile).every(Number.isFinite)).toBe(true);
  });
});
