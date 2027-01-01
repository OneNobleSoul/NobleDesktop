import { describe, expect, it } from 'vitest';
import { across, route, screenAt, seenFrom, type Screen } from './travel';

const main: Screen = { x: 0, y: 0, width: 2560, height: 1440, scale: 1.25 };
const right: Screen = { x: 2560, y: 200, width: 1920, height: 1080, scale: 1 };
const left: Screen = { x: -1920, y: 0, width: 1920, height: 1080, scale: 1 };
const above: Screen = { x: 300, y: -1080, width: 1920, height: 1080, scale: 1 };

describe('the way to another monitor', () => {
  it('leads through the sides that touch', () => {
    expect(route(main, right)).toEqual({ leave: 'right', enter: 'left' });
    expect(route(right, main)).toEqual({ leave: 'left', enter: 'right' });
    expect(route(right, left)).toEqual({ leave: 'left', enter: 'right' });
  });
  it('goes around the corner when one is above the other', () => {
    for (const [a, b] of [[main, above], [above, main]] as const) {
      const { leave, enter } = route(a, b);
      expect(enter).toBe(leave);
    }
  });
});

describe('a hand that crosses the border', () => {
  it('keeps its place on the desk', () => {
    expect(seenFrom(right, main, { x: 2048, y: 400 })).toEqual({ x: 0, y: 300 });
    const there = seenFrom(right, main, { x: 2100, y: 500 });
    const back = seenFrom(main, right, there);
    expect(back.x).toBeCloseTo(2100);
    expect(back.y).toBeCloseTo(500);
  });
  it('finds the monitor under it', () => {
    const all = [main, right, left];
    expect(screenAt(all, 0, { x: 100, y: 100 })).toBe(0);
    expect(screenAt(all, 0, { x: 2048, y: 400 })).toBe(1);
    expect(screenAt(all, 0, { x: -1, y: 10 })).toBe(2);
    expect(screenAt(all, 0, { x: 2048, y: 20 }), 'the gap above the lower one').toBeNull();
    expect(screenAt(all, 7, { x: 0, y: 0 })).toBeNull();
  });
  it('shows the animal on the other one as soon as a part of it is there', () => {
    const all = [main, right, left];
    expect(across(all, 0, { x: 500, y: 500, w: 100, h: 100 })).toBeNull();
    expect(across(all, 0, { x: 2000, y: 500, w: 100, h: 100 })).toBe(1);
    expect(across(all, 0, { x: -40, y: 500, w: 100, h: 100 })).toBe(2);
    expect(across([main, right, { ...right, x: 2560, y: 1280 }], 0, { x: 2040, y: 960, w: 100, h: 200 }), 'most of it').toBe(2);
  });
});
