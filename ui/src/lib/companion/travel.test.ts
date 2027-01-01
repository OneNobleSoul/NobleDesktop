import { describe, expect, it } from 'vitest';
import type { CompanionBehavior, Platform } from '../types';
import { Brain } from './brain';
import type { Side } from './brain/mover';

const WIDTH = 1920;
const GROUND = 1040;
const DT = 1 / 60;
function create(mode: CompanionBehavior = 'roam'): Brain {
  let s = 11;
  const b = new Brain(100, mode, () => (s = (s * 16807) % 2147483647) / 2147483647);
  b.place(WIDTH, GROUND);
  return b;
}
const win = (x: number, y: number, w: number): Platform => ({ hwnd: 1, x, y, w, h: 300 });
/** Seconds until it is gone, or undefined. */
function leave(b: Brain, side: Side, limit = 30): number | undefined {
  let gone: Side | undefined;
  b.onleft = (s) => (gone = s);
  b.leave(side);
  for (let t = 0; t < limit; t += DT) {
    b.tick(DT);
    if (gone) {
      expect(gone).toBe(side);
      return t;
    }
  }
  return undefined;
}

describe('leaving the screen', () => {
  it('walks out on both sides until nothing is left to see', () => {
    for (const side of ['left', 'right'] as const) {
      const b = create();
      expect(leave(b, side, 60)).toBeDefined();
      if (side === 'left') expect(b.x).toBeLessThan(-50);
      else expect(b.x).toBeGreaterThan(WIDTH + 50);
      const { x } = b;
      for (let t = 0; t < 60; t += DT) b.tick(DT);
      expect(b.x, 'waits there').toBe(x);
    }
  });
  it('climbs down from a window first, or walks along one that ends at the edge', () => {
    for (const edge of [win(600, 500, 500), win(700, 500, WIDTH - 700), win(0, 500, WIDTH)]) {
      const b = create();
      b.setPlatforms([edge]);
      b.on = b.world.platforms[0]!;
      b.x = 1000;
      b.y = 500;
      b.rest('sit', 1);
      expect(leave(b, 'right', 40), JSON.stringify(edge)).toBeDefined();
    }
  });
  it('gets up for it, whatever its character is', () => {
    for (const mode of ['sleep', 'followMouse'] as const) {
      const b = create(mode);
      b.setPointer(200, 500, 0);
      if (mode === 'sleep') b.rest('sleep', 120);
      expect(leave(b, 'left', 90), mode).toBeDefined();
    }
  });
  it('runs when it was sent, so nobody waits for it', () => {
    for (const mode of ['roam', 'sleep'] as const) {
      const b = create(mode);
      if (mode === 'sleep') b.rest('sleep', 120);
      let gone = false;
      b.onleft = () => (gone = true);
      b.leave('left', true);
      for (let t = 0; t < 14; t += DT) b.tick(DT);
      expect(gone, mode).toBe(true);
    }
  });
  it('turns around at once when it is called back', () => {
    const b = create();
    b.onleft = () => expect.unreachable();
    b.leave('right', true);
    for (let i = 0; i < 60 && b.x < WIDTH - 60; i++) b.tick(DT);
    b.stay();
    for (let t = 0; t < 10; t += DT) {
      b.tick(DT);
      expect(b.x).toBeLessThan(WIDTH);
    }
  });
  it('stays when a hand takes it', () => {
    const b = create();
    b.leave('left');
    for (let i = 0; i < 30; i++) b.tick(DT);
    b.grab(900, 500);
    b.release();
    let gone = false;
    b.onleft = () => (gone = true);
    for (let t = 0; t < 60; t += DT) b.tick(DT);
    expect(gone).toBe(false);
  });
  it('changes its mind when something better comes up', () => {
    const b = create();
    b.leave('left');
    for (let i = 0; i < 30; i++) b.tick(DT);
    b.stay();
    let left = false;
    b.onleft = () => (left = true);
    b.hunt(5);
    for (let t = 0; t < 40; t += DT) {
      b.setPointer(900, 900, 0);
      b.tick(DT);
    }
    expect(left).toBe(false);
  });
  it('is gone at once without motion', () => {
    const b = create();
    b.still = true;
    expect(leave(b, 'left', 3)).toBeDefined();
  });
});

describe('arriving', () => {
  it('walks in and then goes on as usual', () => {
    for (const side of ['left', 'right'] as const) {
      const b = create();
      b.enter(side);
      expect(b.x < 0 || b.x > WIDTH).toBe(true);
      expect(b.facing).toBe(side === 'left' ? 'right' : 'left');
      for (let t = 0; t < 20; t += DT) b.tick(DT);
      expect(b.x).toBeGreaterThan(0);
      expect(b.x).toBeLessThan(WIDTH);
    }
  });
  it('falls out of the hand onto the ground', () => {
    const b = create();
    b.fallFrom(-30, 300, 200, -400);
    expect(b.pose).toBe('fall');
    for (let t = 0; t < 3; t += DT) b.tick(DT);
    expect(b.y).toBe(GROUND);
    expect(b.x).toBeGreaterThan(0);
  });
});

describe('the wish to see another monitor', () => {
  it('only comes when there is one', () => {
    for (const abroad of [false, true]) {
      const b = create();
      b.abroad = abroad;
      let wishes = 0;
      b.onwander = () => wishes++;
      for (let t = 0; t < 900; t += DT) b.tick(DT);
      if (abroad) {
        expect(wishes).toBeGreaterThan(0);
        expect(wishes, 'not all the time').toBeLessThan(40);
      } else expect(wishes).toBe(0);
    }
  });
});
