import { describe, expect, it } from 'vitest';
import type { Platform } from '../../types';
import { arc, World } from './world';

const p = (hwnd: number, x: number, y: number, w: number, h = 300): Platform => ({ hwnd, x, y, w, h });
function world(...list: Platform[]): World {
  const w = new World(100);
  w.width = 1920;
  w.ground = 1040;
  w.setPlatforms(list);
  return w;
}

describe('surfaces', () => {
  it('ignores edges that are too narrow, too high or off the screen', () => {
    const w = world(p(1, 0, 0, 1920), p(2, 100, 400, 60), p(3, 1900, 500, 400), p(4, 100, 1030, 400), p(5, 300, 500, 400));
    expect(w.platforms.map((x) => x.hwnd)).toEqual([5]);
  });
  it('finds the first edge on the way down, then the ground', () => {
    const w = world(p(1, 100, 700, 400), p(2, 100, 500, 400));
    expect(w.landing(200, 300, 800)?.hwnd).toBe(2);
    expect(w.landing(200, 300, 400)).toBeUndefined();
    expect(w.landing(900, 300, 1200)).toBeNull();
    expect(w.below(200, 600)?.hwnd).toBe(1);
  });
  it('keeps the paws on the surface', () => {
    const w = world(p(1, 100, 500, 400));
    expect(w.clamp(0, w.platforms[0]!)).toBe(132);
    expect(w.clamp(5000, null)).toBe(1888);
  });
});

describe('moving windows', () => {
  const old = p(1, 300, 500, 400);
  it('follows a move', () => {
    const next = world(p(1, 340, 480, 400)).follow(old, 500);
    expect(next).toMatchObject({ dx: 40, dy: -20 });
  });
  it('stays in place when the window is only resized or covered', () => {
    expect(world(p(1, 300, 500, 700)).follow(old, 500)).toMatchObject({ dx: 0, dy: 0 });
    expect(world(p(1, 450, 500, 250)).follow(old, 500)).toMatchObject({ dx: 0, dy: 0 });
  });
  it('lets go when the window is gone, jumps away or the edge below is covered', () => {
    expect(world(p(2, 300, 500, 400)).follow(old, 500)).toBeNull();
    expect(world(p(1, 1300, 500, 400)).follow(old, 500)).toBeNull();
    expect(world(p(1, 600, 500, 100)).follow(old, 400)).toBeNull();
  });
});

it('computes a jump that lands on the target', () => {
  for (const [x, y] of [[400, 600], [-300, 1040], [50, 200]] as const) {
    const g = 2400;
    const a = arc(0, 800, x, y, 50, g);
    const peak = -a.vy / g;
    const top = 800 + a.vy * peak + (g * peak * peak) / 2;
    expect(top).toBeCloseTo(Math.min(800, y) - 50);
    const t = x / a.vx;
    expect(800 + a.vy * t + (g * t * t) / 2).toBeCloseTo(y);
  }
});
