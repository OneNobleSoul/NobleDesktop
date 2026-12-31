import { describe, expect, it } from 'vitest';
import type { MonitorInfo, Rect } from '$lib/types';
import { contentZoom, freePlace, fromRect, keepInside, limits, overlaps, panelSpot, sizeFactor, toRect, workArea } from './layout';

const full: Rect = { x: 0, y: 0, w: 1920, h: 1032 };
const laptop: Rect = { x: 0, y: 0, w: 1366, h: 720 };
const monitor: MonitorInfo = { index: 0, name: 'A', x: 1920, y: 0, width: 2400, height: 1500, scale: 1.25, primary: false, workX: 1920, workY: 50, workWidth: 2400, workHeight: 1450 };

describe('workArea', () => {
  it('leaves out the taskbar when the window covers the monitor', () => {
    expect(workArea(monitor, { w: 1920, h: 1200 })).toEqual({ x: 0, y: 40, w: 1920, h: 1160 });
  });
  it('uses the window when it already is the work area or nothing is known', () => {
    expect(workArea(monitor, { w: 1920, h: 1160 })).toEqual({ x: 0, y: 0, w: 1920, h: 1160 });
    expect(workArea(undefined, { w: 800, h: 600 })).toEqual({ x: 0, y: 0, w: 800, h: 600 });
  });
});

describe('placing', () => {
  it('uses full size on ordinary screens and less on small ones', () => {
    expect(sizeFactor(full)).toBe(1);
    expect(sizeFactor({ w: 3840, h: 2000 })).toBe(1);
    expect(sizeFactor(laptop)).toBeCloseTo(0.711, 2);
    expect(sizeFactor({ w: 600, h: 400 })).toBe(0.5);
  });
  it('shrinks the content only on very small screens', () => {
    expect(contentZoom(laptop)).toBe(1);
    expect(contentZoom({ w: 1280, h: 672 })).toBe(1);
    expect(contentZoom({ w: 1024, h: 644 })).toBeCloseTo(0.82, 2);
  });
  it('keeps widgets inside the screen', () => {
    expect(toRect({ x: 0.95, y: 0.95, w: 320, h: 150 }, full)).toEqual({ x: 1592, y: 874, w: 320, h: 150 });
    expect(toRect({ x: -1, y: 0, w: 5000, h: 100 }, full)).toEqual({ x: 8, y: 8, w: 1904, h: 100 });
  });
  it('does not let neighbours overlap on a laptop when they do not on a large screen', () => {
    const left = { x: 0.6, y: 0.1, w: 360, h: 200 };
    const right = { x: 0.8, y: 0.1, w: 360, h: 200 };
    expect(overlaps(toRect(left, full), toRect(right, full))).toBe(false);
    for (const small of [laptop, { x: 0, y: 0, w: 1280, h: 600 }, { x: 0, y: 0, w: 1024, h: 644 }]) {
      expect(overlaps(toRect(left, small), toRect(right, small))).toBe(false);
    }
  });
  it('survives a round trip on every screen', () => {
    for (const area of [full, laptop, { x: 0, y: 40, w: 1536, h: 824 }]) {
      const rect = { x: 160, y: 96, w: 240, h: 160 };
      expect(toRect(fromRect(rect, area), area)).toEqual(rect);
    }
  });
  it('never asks for more than the screen offers', () => {
    expect(limits('photo', laptop).max.h).toBeLessThanOrEqual(704);
    expect(limits('unknown', full).min.w).toBe(80);
    expect(keepInside({ x: 5000, y: 5000, w: 10, h: 10 }, full)).toEqual({ x: 1902, y: 1014, w: 10, h: 10 });
  });
});

describe('freePlace', () => {
  it('starts in the centre and moves aside for others', () => {
    const size = { w: 304, h: 200 };
    const first = freePlace(size, [], full);
    expect(Math.abs(first.x + 152 - 960)).toBeLessThan(32);
    const second = freePlace(size, [first], full);
    expect(overlaps(first, second)).toBe(false);
  });
  it('gives up gracefully on a full desktop', () => {
    expect(freePlace({ w: 300, h: 300 }, [full], full)).toEqual({ x: 810, y: 366, w: 300, h: 300 });
  });
});

it('puts panels beside the widget and never outside of the screen', () => {
  const size = { w: 360, h: 500 };
  expect(panelSpot({ x: 100, y: 100, w: 200, h: 100 }, size, full)).toEqual({ x: 314, y: 100 });
  expect(panelSpot({ x: 1600, y: 900, w: 200, h: 100 }, size, full)).toEqual({ x: 1226, y: 516 });
  expect(panelSpot({ x: 100, y: 100, w: 1700, h: 700 }, size, full)).toEqual({ x: 1546, y: 100 });
});
