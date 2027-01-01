import { afterEach, describe, expect, it, vi } from 'vitest';
import { bendAt } from './paint';
import { fitArea, stillSize } from './picture';
import { extremes } from './samples';
import { monitorView, sourceArea } from './screen';

afterEach(() => vi.unstubAllGlobals());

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
  it('uses the page in the demo', () => {
    expect(monitorView(true, { x: 0, y: 0 })).toEqual({ x: 0, y: 0, w: window.innerWidth, h: window.innerHeight });
  });
  it('is relative to the monitor of the window', () => {
    vi.stubGlobal('screen', { availLeft: 1920, availTop: 0, width: 2560, height: 1440 });
    vi.stubGlobal('screenX', 2020);
    vi.stubGlobal('screenY', 1300);
    expect(monitorView(false, { x: 48, y: 0 })).toEqual({ x: 148, y: 1300, w: 2560, h: 1440 });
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
