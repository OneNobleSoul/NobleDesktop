import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { EFFECTS, type EffectKind } from '../types';
import { EffectRenderer } from './index';

// A canvas context that accepts every call, so the frame loop runs without a real canvas.
const context = (): unknown =>
  new Proxy({} as Record<string | symbol, unknown>, {
    get: (target, key) => {
      if (key in target) return target[key];
      if (key === 'createImageData') return (w: number, h: number) => ({ data: new Uint8ClampedArray(w * h * 4) });
      return () => ({ addColorStop: () => undefined });
    },
    set: (target, key, value) => ((target[key] = value), true),
  });

let frames: FrameRequestCallback[] = [];
let resize: () => void = () => undefined;
let now = 0;
let reduced = false;
let hidden = false;

/** Runs the loop for a while and returns how many frames it asked for. */
function run(ms: number): number {
  let count = 0;
  for (const end = now + ms; now < end; now += 1000 / 60) {
    vi.advanceTimersByTime(1000 / 60);
    const due = frames;
    frames = [];
    for (const f of due) f(now);
    count += due.length;
  }
  return count;
}

function create(kind: EffectKind, intensity = 0.5): { renderer: EffectRenderer; canvas: HTMLCanvasElement } {
  const canvas = document.createElement('canvas');
  Object.defineProperties(canvas, { clientWidth: { value: 800 }, clientHeight: { value: 600 } });
  const renderer = new EffectRenderer(canvas, { kind, intensity, wind: 0.2, color: '#66ccff' });
  resize();
  return { renderer, canvas };
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
  frames = [];
  now = 0;
  reduced = hidden = false;
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(context as never);
  vi.spyOn(document, 'hidden', 'get').mockImplementation(() => hidden);
  vi.stubGlobal('requestAnimationFrame', (f: FrameRequestCallback) => frames.push(f));
  vi.stubGlobal('cancelAnimationFrame', () => (frames = []));
  vi.stubGlobal('matchMedia', () => ({ matches: reduced, addEventListener: () => undefined, removeEventListener: () => undefined }));
  vi.stubGlobal('ResizeObserver', class {
    constructor(callback: () => void) { resize = callback; }
    observe(): void {}
    disconnect(): void {}
  });
});
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe('EffectRenderer', () => {
  it.each(EFFECTS.filter((k) => k !== 'none'))('draws %s without errors, also after a resize', (kind) => {
    const { renderer } = create(kind, 1);
    expect(run(3000)).toBeGreaterThan(10);
    renderer.update({ intensity: 0.1, wind: -1 });
    resize();
    run(3000);
    renderer.destroy();
    expect(run(100)).toBe(0);
  });

  it('needs no frames for "none", no intensity and reduced motion', () => {
    create('none');
    expect(run(500)).toBe(0);
    create('rain', 0);
    expect(run(500)).toBe(0);
    reduced = true;
    create('rain');
    expect(run(500)).toBe(0);
  });

  it('fades out and stops when paused, and comes back', () => {
    const { renderer } = create('snow');
    run(1000);
    renderer.setPaused(true);
    run(1500);
    expect(run(500)).toBe(0);
    renderer.setPaused(false);
    expect(run(500)).toBeGreaterThan(20);
  });

  it('stops at once while the page is hidden', () => {
    create('rain');
    run(500);
    hidden = true;
    document.dispatchEvent(new Event('visibilitychange'));
    expect(run(500)).toBe(0);
    hidden = false;
    document.dispatchEvent(new Event('visibilitychange'));
    expect(run(500)).toBeGreaterThan(20);
  });

  it('sleeps between shooting stars', () => {
    create('stars', 0.1);
    expect(run(60_000)).toBeLessThan(60 * 60 * 0.6);
  });

  it('keeps the canvas at the size of the element', () => {
    const { canvas } = create('confetti');
    run(200);
    expect([canvas.width, canvas.height]).toEqual([800, 600]);
  });
});
