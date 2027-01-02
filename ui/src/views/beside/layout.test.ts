import { describe, expect, it } from 'vitest';
import { BESIDE_TILES, type BesideTile, type Rect } from '$lib/types';
import { overlaps } from '../desk/layout';
import { layout } from './layout';

const SCREENS = { small: [1024, 728], full: [1920, 1040], large: [2560, 1400], wide: [3440, 1400], upright: [1080, 1880], tiny: [800, 560], square: [1200, 1200] } as const;
/** Every choice of tiles that is not empty. */
const CHOICES = Array.from({ length: 2 ** BESIDE_TILES.length - 1 }, (_, i) => BESIDE_TILES.filter((_, bit) => (i + 1) & (1 << bit)));
const spots = (tiles: readonly BesideTile[], [w, h]: readonly [number, number]) => layout(tiles, { w, h }).spots;
const spot = (list: ({ tile: BesideTile } & Rect)[], tile: BesideTile) => list.find((s) => s.tile === tile)!;

describe.each(Object.entries(SCREENS))('on a %s screen', (_, size) => {
  it.each(CHOICES)('every tile has its own place: %s %s %s %s %s', (...tiles) => {
    const shown = tiles.filter(Boolean);
    const list = spots(shown, size);
    expect(list.map((s) => s.tile).sort()).toEqual([...shown].sort());
    for (const s of list) {
      expect(s.w).toBeGreaterThan(200);
      expect(s.h).toBeGreaterThan(60);
      expect(s.x).toBeGreaterThan(0);
      expect(s.y).toBeGreaterThan(20);
      expect(s.x + s.w).toBeLessThan(size[0]);
      expect(s.y + s.h).toBeLessThan(size[1]);
    }
    for (const [i, a] of list.entries()) for (const b of list.slice(i + 1)) expect(overlaps(a, b)).toBe(false);
  });
});

it('has two columns on a wide screen and one on an upright one', () => {
  const wide = spots(BESIDE_TILES, SCREENS.full);
  expect(new Set(wide.map((s) => s.x)).size).toBe(2);
  expect(spot(wide, 'mixer').x).toBe(spot(wide, 'music').x);
  const upright = spots(BESIDE_TILES, SCREENS.upright);
  expect(upright.map((s) => s.tile)).toEqual(['clock', 'music', 'mixer', 'messages', 'playtime']);
  expect(new Set(upright.map((s) => s.x)).size).toBe(1);
});

it('gives the room of an empty column to the other one', () => {
  const both = spot(spots(['music', 'mixer', 'clock'], SCREENS.full), 'music');
  const alone = spot(spots(['music', 'mixer'], SCREENS.full), 'music');
  expect(alone.w).toBeGreaterThan(both.w * 1.7);
  expect(spots(['clock'], [1280, 720])[0]).toMatchObject({ x: 28, w: 1224 });
});

it('draws more on a larger screen larger, within limits', () => {
  const zoom = ([w, h]: readonly [number, number]) => layout(BESIDE_TILES, { w, h }).zoom;
  expect(zoom([1280, 720])).toBe(1);
  expect(zoom([720, 1280])).toBe(1);
  expect(zoom(SCREENS.full)).toBeCloseTo(1.44, 1);
  expect(zoom([5120, 2880])).toBe(2);
  expect(zoom([400, 300])).toBe(0.7);
});

it('keeps together on a very wide screen', () => {
  const { side, spots: list } = layout(BESIDE_TILES, { w: 3440, h: 1400 });
  expect(side).toBeGreaterThan(300);
  expect(Math.min(...list.map((s) => s.x))).toBe(Math.round(side));
});
