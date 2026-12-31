import { describe, expect, it } from 'vitest';
import type { DockStyle, MonitorInfo } from '$lib/types';
import { companionSpot, deskArea, deskSize, stillSize } from './layout';

const desk = { width: 1920, height: 1080 };
const monitor = (over: Partial<MonitorInfo>): MonitorInfo => ({
  index: 0, name: '', x: 0, y: 0, width: 1920, height: 1080, scale: 1, primary: true, workX: 0, workY: 0, workWidth: 1920, workHeight: 1040, ...over,
});

describe('stillSize', () => {
  it('uses the next fixed width and keeps the shape', () => {
    expect(stillSize(200, 112.5, 1)).toEqual({ width: 240, height: 135 });
    expect(stillSize(200, 112.5, 2)).toEqual({ width: 640, height: 360 });
    expect(stillSize(4000, 2250, 2)).toEqual({ width: 1440, height: 810 });
    expect(stillSize(0, 0, 1)).toEqual({ width: 0, height: 0 });
  });
});

describe('deskSize', () => {
  it('uses CSS pixels of the primary monitor', () => {
    const env = { monitors: [monitor({ primary: false }), monitor({ width: 3840, height: 2160, scale: 1.5 })] };
    expect(deskSize(env)).toEqual({ width: 2560, height: 1440 });
  });
  it('limits extreme shapes and survives missing monitors', () => {
    expect(deskSize({ monitors: [monitor({ width: 1080, height: 1920 })] })).toEqual({ width: 1280, height: 960 });
    expect(deskSize({ monitors: [] })).toEqual(desk);
  });
});

describe('deskArea', () => {
  it('leaves out the taskbar', () => {
    expect(deskArea({ monitors: [monitor({})] })).toEqual({ x: 0, y: 0, w: 1920, h: 1040 });
    expect(deskArea({ monitors: [] })).toEqual({ x: 0, y: 0, w: 1920, h: 1080 });
  });
});

describe('companionSpot', () => {
  const dock: DockStyle = { edge: 'bottom', iconSize: 44, magnify: true, showClock: true };
  it('sits on a dock at the bottom and on the floor otherwise', () => {
    expect(companionSpot(dock, 96, desk).top).toBeLessThan(companionSpot({ ...dock, edge: 'left' }, 96, desk).top);
    expect(companionSpot(null, 96, desk).top).toBe(984);
  });
});
