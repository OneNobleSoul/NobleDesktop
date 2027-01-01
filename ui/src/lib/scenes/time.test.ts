import { describe, expect, it } from 'vitest';
import { CYCLE, fadeStep, nextDue, sceneTime, smooth, wrapAlpha, WRAP_FADE } from './time';

describe('sceneTime', () => {
  it('counts seconds and wraps after one cycle', () => {
    expect(sceneTime(1500)).toBe(1.5);
    expect(sceneTime((CYCLE + 3) * 1000)).toBe(3);
  });
});

describe('wrapAlpha', () => {
  it('is zero for almost the whole cycle', () => {
    expect(wrapAlpha(0)).toBe(0);
    expect(wrapAlpha(CYCLE - WRAP_FADE)).toBe(0);
  });

  it('rises to one until the cycle ends', () => {
    expect(wrapAlpha(CYCLE - WRAP_FADE / 2)).toBeCloseTo(0.5);
    expect(wrapAlpha(CYCLE - 0.001)).toBeCloseTo(1, 5);
  });
});

describe('fadeStep', () => {
  it('adds up to the smooth curve, however the frames are spaced', () => {
    let shown = 0;
    let from = 0;
    for (const to of [0.05, 0.2, 0.31, 0.6, 0.85]) {
      shown += (1 - shown) * fadeStep(from, to);
      expect(shown).toBeCloseTo(smooth(to));
      from = to;
    }
    expect(fadeStep(from, 1)).toBe(1);
  });

  it('stays opaque after the end', () => {
    expect(fadeStep(1, 1)).toBe(1);
  });
});

describe('nextDue', () => {
  /** Number of frames drawn in one second on a display with the given refresh rate. */
  function frames(fps: number, refresh: number): number {
    let due = 0;
    let count = 0;
    for (let i = 1; i <= refresh * 10; i++) {
      const now = (i * 1000) / refresh;
      if (now < due) continue;
      due = nextDue(due, now, fps);
      count++;
    }
    return count / 10;
  }

  it('meets the cap on average, also when it does not divide the refresh rate', () => {
    expect(frames(30, 60)).toBeCloseTo(30, 0);
    expect(frames(24, 60)).toBeCloseTo(24, 0);
    expect(frames(30, 144)).toBeCloseTo(30, 0);
  });

  it('does not catch up on frames that were missed during a pause', () => {
    expect(nextDue(100, 5000, 50)).toBe(5020);
  });
});
