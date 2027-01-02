import { afterEach, describe, expect, it, vi } from 'vitest';
import { bendAt } from './paint';
import { fitArea, stillSize } from './picture';
import { extremes } from './samples';
import type { MonitorInfo } from '../types';
import { belowDock, monitorView, sourceArea } from './screen';

afterEach(() => {
  vi.unstubAllGlobals();
  history.replaceState(null, '', '/');
});

describe('sourceArea', () => {
  const view = { x: 0, y: 0, w: 1920, h: 1080 };
  const picture = { width: 640, height: 360 };
  it('scales the element to the picture', () => {
    expect(sourceArea({ x: 300, y: 150, w: 600, h: 300 }, view, picture)).toEqual({ x: 100, y: 50, w: 200, h: 100 });
  });
  it('adds the position of the window on its monitor', () => {
    expect(sourceArea({ x: 0, y: 0, w: 300, h: 60 }, { ...view, x: 900, y: 990 }, picture)).toEqual({ x: 300, y: 330, w: 100, h: 20 });
  });
  it('stays inside of the picture', () => {
    const a = sourceArea({ x: -200, y: 1050, w: 600, h: 300 }, view, picture);
    expect(a).toEqual({ x: 0, y: 260, w: 200, h: 100 });
  });
});

describe('monitorView', () => {
  const monitor = (part: Partial<MonitorInfo>): MonitorInfo => ({
    index: 0, name: '', x: 0, y: 0, width: 1920, height: 1080, scale: 1, primary: false, workX: 0, workY: 0, workWidth: 1920, workHeight: 1080, ...part,
  });
  const main = monitor({ primary: true });
  const area = (x: number, y: number, w: number, h: number) => ({ x, y, w, h });
  const whole = area(0, 0, 1920, 1080);
  const at = (screen: object, x: number, y: number) => {
    vi.stubGlobal('screen', screen);
    vi.stubGlobal('screenX', x);
    vi.stubGlobal('screenY', y);
  };
  it('uses the page in the demo', () => {
    expect(monitorView(true, [main], [whole])).toEqual({ x: 0, y: 0, w: window.innerWidth, h: window.innerHeight });
  });
  it('is relative to the monitor of the window', () => {
    at({ availLeft: 1968, availTop: 0, width: 2560, height: 1440 }, 2068, 1300);
    const second = monitor({ x: 1920, width: 3840, height: 2160, scale: 1.5 });
    expect(monitorView(false, [main, second], [whole, area(1992, 0, 3768, 2160)])).toEqual({ x: 148, y: 1300, w: 2560, h: 1440 });
  });
  it('is not misled by a dock that floats at the top or on the left', () => {
    const docked = { ...main, workX: 124, workY: 76 };
    at({ availLeft: 48, availTop: 0, width: 1920, height: 1080 }, 48, 76);
    expect(monitorView(false, [docked], [area(48, 0, 1872, 1080)])).toEqual({ x: 48, y: 76, w: 1920, h: 1080 });
    at({ availLeft: -1920, availTop: 0, width: 1920, height: 1080 }, -1920, 0);
    expect(monitorView(false, [docked, monitor({ x: -1920, workX: -1920 })], [whole, area(-1920, 0, 1920, 1080)])).toEqual({ x: 0, y: 0, w: 1920, h: 1080 });
  });
  it('is not misled by a dock on another monitor either', () => {
    // A taskbar of 40 at the top there, and below it a dock that takes 114 with 150 %.
    const left = monitor({ x: -3840, width: 3840, height: 2160, scale: 1.5, workX: -3840 + 114, workY: 60 + 114 });
    at({ availLeft: -2560, availTop: 40, width: 2560, height: 1440 }, -2560 + 76, 40 + 76);
    expect(monitorView(false, [main, left], [whole, area(-3840, 60, 3840, 2100)])).toEqual({ x: 76, y: 116, w: 2560, h: 1440 });
  });
  it('tells two other monitors of the same size apart by the address', () => {
    const [left, right] = [monitor({ index: 1, x: -1920 }), monitor({ index: 2, x: 1920 })];
    const areas = [whole, area(-1920, 0, 1920, 1080), area(1980, 30, 1860, 1050)];
    at({ availLeft: 1980, availTop: 30, width: 1920, height: 1080 }, 1980, 30);
    history.replaceState(null, '', '?view=desk&monitor=2');
    expect(monitorView(false, [main, left, right], areas)).toEqual({ x: 60, y: 30, w: 1920, h: 1080 });
    history.replaceState(null, '', '?view=desk&monitor=7');
    expect(monitorView(false, [main, left, right], areas), 'the first one that fits').toEqual({ x: 0, y: 0, w: 1920, h: 1080 });
  });
  it('tells a maximized window what the dock covers', () => {
    const laptop = { ...main, scale: 1.25, workHeight: 1032 - 95 };
    at({ availLeft: 0, availTop: 0, availWidth: 1536, availHeight: 826 }, 0, 0);
    const real = area(0, 0, 1920, 1032);
    expect(belowDock([laptop], [real])).toEqual([0, 0, 76, 0]);
    expect(belowDock([{ ...laptop, workX: 95, workWidth: 1825, workHeight: 1032 }], [real])).toEqual([0, 0, 0, 76]);
    expect(belowDock([{ ...laptop, workHeight: 1032 }], [real])).toEqual([0, 0, 0, 0]);
    expect(belowDock([laptop], []), 'before the first answer').toEqual([0, 0, 0, 0]);
    at({ availLeft: 1536, availTop: 0, availWidth: 1920, availHeight: 1040, width: 1920, height: 1080 }, 1536, 0);
    const second = monitor({ x: 1920, workX: 1920, workHeight: 1040 });
    expect(belowDock([laptop, second], [real, area(1920, 0, 1920, 1040)])).toEqual([0, 0, 0, 0]);
    expect(belowDock([laptop, { ...second, workY: 76, workHeight: 964 }], [real, area(1920, 0, 1920, 1040)])).toEqual([76, 0, 0, 0]);
  });
});

describe('fitArea', () => {
  const view = { w: 1600, h: 900 };
  const square = { w: 400, h: 400 };
  it('covers, contains, stretches and centres', () => {
    expect(fitArea('cover', square, view)).toEqual({ x: 0, y: -350, w: 1600, h: 1600 });
    expect(fitArea('contain', square, view)).toEqual({ x: 350, y: 0, w: 900, h: 900 });
    expect(fitArea('stretch', square, view)).toEqual({ x: 0, y: 0, w: 1600, h: 900 });
    expect(fitArea('center', square, view)).toEqual({ x: 600, y: 250, w: 400, h: 400 });
  });
});

describe('helpers', () => {
  it('limits the longer side of the still', () => {
    expect(stillSize(1920, 1080)).toEqual({ width: 640, height: 360 });
    expect(stillSize(1080, 1920)).toEqual({ width: 360, height: 640 });
  });
  it('bends most at the rim and not at all inside', () => {
    expect(bendAt(0)).toBe(1);
    expect(bendAt(1)).toBe(0);
    expect(bendAt(0.3)).toBeGreaterThan(bendAt(0.6));
  });
  it('finds the darkest and lightest cell of an area', () => {
    const data = new Uint8ClampedArray(4 * 4);
    [[10, 10, 10], [200, 200, 200], [90, 90, 90], [255, 255, 255]].forEach((c, i) => data.set([...c, 255], i * 4));
    const samples = { data, width: 4, height: 1 };
    expect(extremes(samples, { x: 0, y: 0, w: 0.7, h: 1 })).toEqual([[10, 10, 10], [200, 200, 200]]);
    expect(extremes(samples, { x: 0.75, y: 0, w: 0.25, h: 1 })).toEqual([[255, 255, 255], [255, 255, 255]]);
  });
});
