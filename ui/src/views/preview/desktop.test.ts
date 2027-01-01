import { describe, expect, it } from 'vitest';
import type { Rect } from '$lib/types';
import { firstPlace, HUB, insets, platforms, pressed, reachable, restack, workArea } from './desktop';

type Placed = { id: number; rect: Rect };
const area = workArea({ width: 1366, height: 768 }, insets('bottom', 72));

describe('places', () => {
  it('leaves the edge of the dock free', () => {
    expect(area).toEqual({ x: 0, y: 0, w: 1366, h: 696 });
    expect(workArea({ width: 1000, height: 800 }, insets('left', 60))).toEqual({ x: 60, y: 0, w: 940, h: 800 });
  });
  it('fits every window into small screens', () => {
    const tiny = { x: 0, y: 0, w: 700, h: 500 };
    for (const [id, process] of [[1, 'chrome.exe'], [2, 'code.exe'], [3, 'spotify.exe'], [HUB, ''], [9, 'other.exe']] as const) {
      const r = firstPlace(id, process, tiny);
      expect(r.x).toBeGreaterThanOrEqual(0);
      expect(r.x + r.w).toBeLessThanOrEqual(700);
      expect(r.y + r.h).toBeLessThanOrEqual(500);
    }
  });
  it('keeps the title bar in reach', () => {
    expect(reachable({ x: -900, y: -50, w: 600, h: 400 }, area)).toMatchObject({ x: -480, y: 0 });
    expect(reachable({ x: 5000, y: 5000, w: 600, h: 400 }, area)).toMatchObject({ x: 1246, y: 656 });
  });
});

describe('restack', () => {
  const w = (hwnd: number, focused = false) => ({ hwnd, focused });
  it('puts the focused window in front', () => {
    expect(restack([], [w(1, true), w(2), w(3)])).toEqual([3, 2, 1]);
    expect(restack([3, 2, 1], [w(1), w(2, true), w(3)])).toEqual([3, 1, 2]);
  });
  it('forgets closed windows and keeps the hub', () => {
    expect(restack([3, HUB, 1], [w(1)])).toEqual([HUB, 1]);
  });
  it('offers the visible part of every upper edge', () => {
    const [a, b, c, d, e] = [[0, 100, 600, 300], [100, 50, 200, 300], [90, 60, 220, 100], [80, 40, 100, 100], [85, 70, 10, 10]].map(([x, y, w, h], i) => ({ id: i + 1, rect: { x, y, w, h } as Rect })) as [Placed, Placed, Placed, Placed, Placed];
    expect(platforms([b, a])).toEqual([{ hwnd: 2, ...b.rect }, { hwnd: 1, x: 300, y: 100, w: 300, h: 300 }]);
    expect(platforms([d, e]).map((p) => p.hwnd)).toEqual([4]);
    expect(platforms([b, c])[1]).toMatchObject({ x: 90, w: 10 });
  });
});

describe('pressed', () => {
  const key = (code: string, k: string, mods: Partial<KeyboardEvent> = {}) => ({ ctrlKey: true, altKey: true, shiftKey: false, metaKey: false, code, key: k, ...mods });
  it('compares keys and modifiers', () => {
    expect(pressed('Ctrl+Alt+Space', key('Space', ' '))).toBe(true);
    expect(pressed('Ctrl+Alt+V', key('KeyV', '√'))).toBe(true);
    expect(pressed('Ctrl+Alt+V', key('KeyV', 'v', { shiftKey: true }))).toBe(false);
    expect(pressed('', key('KeyV', 'v'))).toBe(false);
  });
});
