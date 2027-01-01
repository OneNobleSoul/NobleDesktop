import { afterEach, expect, it, vi } from 'vitest';
import { Roller } from './roller.svelte';

const motion = (reduced: boolean) => vi.stubGlobal('matchMedia', () => ({ matches: reduced }));
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it('ends with the result after 600 milliseconds', () => {
  motion(false);
  vi.useFakeTimers();
  const roller = new Roller<number>();
  let faces = 0;
  roller.roll(7, () => --faces);
  expect([roller.rolling, roller.face, roller.last]).toEqual([true, -1, 7]);
  vi.advanceTimersByTime(599);
  expect(roller.rolling).toBe(true);
  vi.advanceTimersByTime(1);
  expect([roller.rolling, roller.face]).toEqual([false, 7]);
});

it('forgets what it showed when cleared', () => {
  motion(false);
  vi.useFakeTimers();
  const roller = new Roller<number>();
  roller.roll(7, () => 0);
  roller.clear();
  vi.advanceTimersByTime(1000);
  expect([roller.rolling, roller.face, roller.last]).toEqual([false, undefined, 7]);
});

it('shows the result at once when less motion is wanted', () => {
  motion(true);
  const roller = new Roller<number>();
  roller.roll(7, () => 0);
  expect([roller.rolling, roller.face]).toEqual([false, 7]);
});
