import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { Loop } from './loop';

let hidden = false;
beforeEach(() => {
  hidden = false;
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'requestAnimationFrame', 'cancelAnimationFrame', 'performance'] });
  vi.spyOn(document, 'hidden', 'get').mockImplementation(() => hidden);
});
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

const setHidden = (value: boolean) => {
  hidden = value;
  document.dispatchEvent(new Event('visibilitychange'));
};

it('runs at the pace the step asks for', () => {
  let wait = 0;
  const step = vi.fn(() => wait);
  const loop = new Loop(step);
  loop.start();
  vi.advanceTimersByTime(1000);
  expect(step.mock.calls.length).toBeGreaterThan(50);
  wait = 100;
  vi.advanceTimersByTime(100);
  step.mockClear();
  vi.advanceTimersByTime(1000);
  expect(step.mock.calls.length).toBeLessThanOrEqual(10);
  loop.stop();
});

it('does nothing after stop or while the window is hidden', () => {
  const step = vi.fn(() => 0);
  const loop = new Loop(step);
  loop.start();
  vi.advanceTimersByTime(100);
  setHidden(true);
  step.mockClear();
  vi.advanceTimersByTime(5000);
  loop.kick();
  expect(vi.getTimerCount()).toBe(0);
  expect(step).not.toHaveBeenCalled();

  setHidden(false);
  vi.advanceTimersByTime(100);
  expect(step).toHaveBeenCalled();
  loop.stop();
  step.mockClear();
  loop.kick();
  setHidden(false);
  vi.advanceTimersByTime(1000);
  expect(step).not.toHaveBeenCalled();
  expect(vi.getTimerCount()).toBe(0);
});

it('cuts a pause short on kick', () => {
  const step = vi.fn(() => 5000);
  const loop = new Loop(step);
  loop.start();
  vi.advanceTimersByTime(50);
  expect(step).toHaveBeenCalledTimes(1);
  loop.kick();
  vi.advanceTimersByTime(50);
  expect(step).toHaveBeenCalledTimes(2);
  loop.stop();
});
