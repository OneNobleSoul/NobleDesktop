import { describe, expect, it } from 'vitest';
import type { DockEdge, MonitorInfo } from '$lib/types';
import { clampCentre, edgeRect, fitIcon, hasNeighbour, hitRegions, INNER_SENSOR, MARGIN, metrics, windowSize } from './layout';

const area = { width: 1000, height: 200 };
const m = metrics(44, true);
const screen = { width: 1920, height: 1080 };
const needs = { bar: 600, tooltip: { main: 260, cross: 44 }, menu: null };

describe('dock layout', () => {
  it('fits icons into small screens', () => {
    expect(fitIcon(44, 10, 200, 1300)).toBe(44);
    const icon = fitIcon(64, 20, 200, 1300);
    expect(icon).toBeLessThan(64);
    expect(20 * metrics(icon, false).slot + 212).toBeLessThanOrEqual(1300);
    expect(fitIcon(44, 500, 0, 800)).toBe(20);
  });
  it('has room for the magnification and swaps the axes', () => {
    const bottom = windowSize('bottom', m, needs, screen);
    expect(bottom.width).toBeGreaterThanOrEqual(600 + 2 * m.growth);
    expect(bottom.height).toBe(MARGIN + m.thickness + m.rise + 44);
    expect(windowSize('left', m, needs, screen)).toEqual({ width: bottom.height, height: bottom.width });
  });
  it('grows for an open menu', () => {
    const closed = windowSize('bottom', m, needs, screen);
    const open = windowSize('bottom', m, { ...needs, bar: 200, menu: { main: 280, cross: 320 } }, screen);
    expect(open.height).toBeGreaterThan(closed.height + 200);
    expect(open.width).toBeGreaterThanOrEqual(320);
  });
  it('never gets larger than the screen', () => {
    expect(windowSize('left', m, { ...needs, bar: 1060 }, screen).height).toBe(1080);
  });
  it('lies at every edge', () => {
    expect(edgeRect('bottom', area, 600, 70)).toEqual({ x: 200, y: 130, w: 600, h: 70 });
    expect(edgeRect('top', area, 600, 70)).toEqual({ x: 200, y: 0, w: 600, h: 70 });
    expect(edgeRect('left', area, 100, 70)).toEqual({ x: 0, y: 50, w: 70, h: 100 });
    expect(edgeRect('right', area, 100, 70)).toEqual({ x: 930, y: 50, w: 70, h: 100 });
  });
  it('leaves two pixels while hidden and everything while a menu is open', () => {
    expect(hitRegions('bottom', area, m, 600, 'hidden')).toEqual([{ x: 200, y: 198, w: 600, h: 2 }]);
    expect(hitRegions('right', area, m, 100, 'hidden', INNER_SENSOR)).toEqual([{ x: 994, y: 50, w: 6, h: 100 }]);
    expect(hitRegions('bottom', area, m, 600, 'menu')).toEqual([{ x: 0, y: 0, w: 1000, h: 200 }]);
    const [rest] = hitRegions('bottom', area, m, 600, 'rest');
    const [hover] = hitRegions('bottom', area, m, 600, 'hover');
    expect(hover!.h - rest!.h).toBe(m.rise);
    expect(rest!.y + rest!.h).toBe(200);
  });
  it('knows the edges where the pointer goes on to another monitor', () => {
    const monitor = (x: number, y: number, width = 1920, height = 1080) => ({ x, y, width, height }) as MonitorInfo;
    const main = monitor(0, 0);
    // To the left and a little lower, above, and one that only shares a corner.
    const all = [main, monitor(-1920, 300), monitor(200, -1080), monitor(1920, 1080)];
    const inner = (own: MonitorInfo) => (['left', 'top', 'right', 'bottom'] as const satisfies DockEdge[]).filter((edge) => hasNeighbour(edge, own, all));
    expect(all.map(inner)).toEqual([['left', 'top'], ['right'], ['bottom'], []]);
    expect(hasNeighbour('left', main, [main])).toBe(false);
  });
  it('keeps menus inside', () => {
    expect(clampCentre(20, 200, 1000)).toBe(6);
    expect(clampCentre(990, 200, 1000)).toBe(794);
    expect(clampCentre(500, 200, 1000)).toBe(400);
  });
});
