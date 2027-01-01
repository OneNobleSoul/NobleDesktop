import { describe, expect, it } from 'vitest';
import type { DiskNode } from '$lib/types';
import { bySize, crumbs, REST } from './paths';
import { squarify } from './squarify';

describe('squarify', () => {
  const weights = [60, 30, 25, 10, 6, 3, 1];
  const tiles = squarify(weights, (w) => w, 800, 400);
  it('fills the area in proportion', () => {
    const scale = (800 * 400) / weights.reduce((a, b) => a + b);
    expect(tiles).toHaveLength(weights.length);
    for (const t of tiles) expect(t.w * t.h).toBeCloseTo(t.item * scale, 3);
  });
  it('stays inside and does not overlap', () => {
    for (const t of tiles) {
      expect(t.x).toBeGreaterThanOrEqual(-1e-6);
      expect(t.x + t.w).toBeLessThanOrEqual(800 + 1e-6);
      expect(t.y + t.h).toBeLessThanOrEqual(400 + 1e-6);
      for (const o of tiles) {
        if (o === t) continue;
        const apart = t.x + t.w <= o.x + 1e-6 || o.x + o.w <= t.x + 1e-6 || t.y + t.h <= o.y + 1e-6 || o.y + o.h <= t.y + 1e-6;
        expect(apart).toBe(true);
      }
    }
  });
  it('keeps tiles close to squares', () => {
    expect(Math.max(...tiles.map((t) => Math.max(t.w / t.h, t.h / t.w)))).toBeLessThan(4);
  });
  it('survives empty input', () => {
    expect(squarify([], () => 1, 10, 10)).toEqual([]);
    expect(squarify([0, 0], (w) => w, 10, 10)).toEqual([]);
    expect(squarify([1], (w) => w, 0, 10)).toEqual([]);
  });
});

describe('crumbs', () => {
  it('splits Windows paths', () => {
    expect(crumbs('C:\\', 'C:\\Users\\Mia')).toEqual([{ name: 'C:', path: 'C:\\' }, { name: 'Users', path: 'C:\\Users' }, { name: 'Mia', path: 'C:\\Users\\Mia' }]);
    expect(crumbs('D:\\Daten', 'D:\\Daten')).toEqual([{ name: 'Daten', path: 'D:\\Daten' }]);
    expect(crumbs('C:', 'C:\\Users').at(-1)).toEqual({ name: 'Users', path: 'C:\\Users' });
  });
  it('splits other paths', () => {
    expect(crumbs('/home', '/home/mia/a').map((c) => c.path)).toEqual(['/home', '/home/mia', '/home/mia/a']);
  });
});

describe('bySize', () => {
  it('puts the rest last', () => {
    const node = (name: string, bytes: number): DiskNode => ({ name, path: name, bytes, files: 1, isDir: true, children: [] });
    expect(bySize([node('a', 1), node(REST, 50), node('b', 9), node('c', 0)]).map((n) => n.name)).toEqual(['b', 'a', REST]);
  });
});
