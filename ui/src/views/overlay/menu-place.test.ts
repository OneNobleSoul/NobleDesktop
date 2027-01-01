import { describe, expect, it } from 'vitest';
import type { Rect } from '$lib/types';
import { menuSpot } from './menu-place';

const W = 220;
const H = 260;
const animal = (x: number, y: number): Rect => ({ x, y, w: 60, h: 90 });
const spot = (at: Rect, width = 1920, height = 1080) => menuSpot(at, W, H, width, height);

describe('menu of the animal', () => {
  it('opens centred above the head', () => {
    const at = animal(900, 950);
    const s = spot(at);
    expect(s.side).toBe('above');
    expect(s.x + W / 2).toBe(930);
    expect(s.y + H).toBeLessThan(at.y);
  });

  it('opens beside an animal near the upper edge, where there is more room', () => {
    const left = animal(300, 100);
    expect(spot(left)).toMatchObject({ side: 'right' });
    expect(spot(left).x).toBeGreaterThan(left.x + left.w);
    const right = animal(1500, 100);
    expect(spot(right)).toMatchObject({ side: 'left' });
    expect(spot(right).x + W).toBeLessThan(right.x);
  });

  it('is always completely on the screen', () => {
    for (const [width, height] of [[1920, 1080], [1280, 720], [420, 300]] as const) {
      for (let x = -80; x <= width + 20; x += 37) {
        for (let y = -90; y <= height + 20; y += 31) {
          const s = spot(animal(x, y), width, height);
          expect(s.x).toBeGreaterThanOrEqual(10);
          expect(s.y).toBeGreaterThanOrEqual(10);
          expect(s.x + W).toBeLessThanOrEqual(width - 10);
          expect(s.y + H).toBeLessThanOrEqual(height - 10);
        }
      }
    }
  });
});
