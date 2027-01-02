import { describe, expect, it } from 'vitest';
import { arrowHead, pulled, shifted, squared, straight, touched } from './marks';

const size = { width: 100, height: 60 };

describe('touched', () => {
  it('takes every pixel that is covered in part', () => {
    expect(touched({ x: 10.01, y: 20.99 }, { x: 30.01, y: 40 }, size)).toEqual({ x: 10, y: 20, w: 21, h: 20 });
    expect(touched({ x: 30.01, y: 40 }, { x: 10.99, y: 20.5 }, size)).toEqual({ x: 10, y: 20, w: 21, h: 20 });
  });

  it('reaches the last row and column, and no further', () => {
    expect(touched({ x: -20, y: -3.5 }, { x: 400, y: 59.01 }, size)).toEqual({ x: 0, y: 0, w: 100, h: 60 });
    expect(touched({ x: 99.9, y: 59.2 }, { x: 180, y: 90 }, size)).toEqual({ x: 99, y: 59, w: 1, h: 1 });
  });

  it('is never empty, even beside the picture', () => {
    for (const at of [{ x: 120, y: 80 }, { x: -9, y: -9 }, { x: 100, y: 60 }, { x: 5, y: 5 }]) {
      const { x, y, w, h } = touched(at, at, size);
      expect([w, h]).toEqual([1, 1]);
      expect(x >= 0 && y >= 0 && x + w <= size.width && y + h <= size.height).toBe(true);
    }
  });
});

it('holds lines at steps of 45 degrees and boxes square', () => {
  expect(straight({ x: 10, y: 10 }, { x: 50, y: 13 })).toEqual({ x: 50, y: 10 });
  const end = straight({ x: 10, y: 10 }, { x: 30, y: 34 });
  expect(end.x).toBeCloseTo(32);
  expect(end.y).toBeCloseTo(32);
  expect(squared({ x: 50, y: 50 }, { x: 40, y: 20 })).toEqual({ x: 20, y: 20 });
});

it('keeps the head of a short arrow smaller than the arrow', () => {
  const { left, neck } = arrowHead({ x: 0, y: 0 }, { x: 10, y: 0 }, 7);
  expect(left.x).toBeGreaterThan(0);
  expect(neck.x).toBeGreaterThan(left.x);
  expect(neck.x).toBeLessThan(10);
});

describe('crop frame', () => {
  const frame = { x: 20, y: 10, w: 40, h: 30 };

  it('moves only the sides of its handle and turns over', () => {
    expect(pulled(frame, 'e', { x: 90, y: 0 }, size)).toEqual({ x: 20, y: 10, w: 70, h: 30 });
    expect(pulled(frame, 'nw', { x: 25.4, y: -8 }, size)).toEqual({ x: 25, y: 0, w: 35, h: 40 });
    expect(pulled(frame, 'w', { x: 80, y: 0 }, size)).toEqual({ x: 60, y: 10, w: 20, h: 30 });
  });

  it('stays in the picture when it is moved', () => {
    expect(shifted(frame, { x: 500, y: -500 }, size)).toEqual({ x: 60, y: 0, w: 40, h: 30 });
  });
});
