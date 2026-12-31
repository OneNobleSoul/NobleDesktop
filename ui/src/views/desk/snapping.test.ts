import { describe, expect, it } from 'vitest';
import type { Rect } from '$lib/types';
import type { Limits } from './layout';
import { EDGE, GAP, snapMove, snapResize } from './snapping';

const area: Rect = { x: 0, y: 0, w: 1920, h: 1032 };
const other: Rect = { x: 400, y: 200, w: 300, h: 200 };
const limits: Limits = { min: { w: 100, h: 100 }, max: { w: 800, h: 800 } };

describe('snapMove', () => {
  it('uses the grid in the open', () => {
    const { rect, guides } = snapMove({ x: 1201, y: 701, w: 200, h: 100 }, [other], area);
    expect(rect).toEqual({ x: 1200, y: 704, w: 200, h: 100 });
    expect(guides).toEqual([]);
  });
  it('aligns edges with other widgets', () => {
    const { rect, guides } = snapMove({ x: 404, y: 603, w: 200, h: 100 }, [other], area);
    expect(rect.x).toBe(400);
    expect(guides).toEqual([{ axis: 'x', at: 400, from: 200, to: rect.y + 100 }]);
  });
  it('keeps the usual gap between neighbours', () => {
    const { rect, guides } = snapMove({ x: 712, y: 204, w: 200, h: 100 }, [other], area);
    expect(rect).toMatchObject({ x: 700 + GAP, y: 200 });
    expect(guides.map((g) => g.at)).toEqual([700, 200]);
  });
  it('ignores the gap of widgets that are far away in the other direction', () => {
    expect(snapMove({ x: 713, y: 804, w: 200, h: 100 }, [other], area).rect.x).toBe(712);
  });
  it('finds the centre and the edge of the screen', () => {
    expect(snapMove({ x: 857, y: 500, w: 200, h: 100 }, [], area).rect.x).toBe(860);
    expect(snapMove({ x: 20, y: 500, w: 200, h: 100 }, [], area).rect.x).toBe(EDGE);
    expect(snapMove({ x: 1700, y: 500, w: 200, h: 100 }, [], area).rect.x).toBe(1920 - EDGE - 200);
  });
  it('starts the grid at the work area', () => {
    const shifted = { x: 0, y: 40, w: 1920, h: 1000 };
    expect((snapMove({ x: 1200, y: 303, w: 200, h: 100 }, [], shifted).rect.y - 40) % 8).toBe(0);
  });
});

describe('snapResize', () => {
  it('stays inside the limits and the screen', () => {
    expect(snapResize({ x: 1000, y: 500, w: 20, h: 3000 }, [], area, limits).rect).toMatchObject({ w: 100, h: 524 });
    expect(snapResize({ x: 100, y: 100, w: 3000, h: 300 }, [], area, limits).rect.w).toBe(800);
  });
  it('takes over the size of another widget', () => {
    const { rect, guides } = snapResize({ x: 1000, y: 700, w: 304, h: 145 }, [other], area, limits);
    expect(rect).toMatchObject({ w: 300, h: 144 });
    expect(guides).toHaveLength(1);
  });
  it('does not move the opposite corner', () => {
    expect(snapResize({ x: 13, y: 17, w: 150, h: 150 }, [other], area, limits).rect).toMatchObject({ x: 13, y: 17 });
  });
});
