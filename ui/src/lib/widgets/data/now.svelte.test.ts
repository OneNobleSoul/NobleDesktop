import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { nextTick, useMinutes, useSeconds, type Now } from './now.svelte';

vi.mock('../context', () => ({ isPreview: () => false }));

function mount(hook: () => Now): { live: Now; unmount: () => void } {
  let live!: Now;
  const unmount = $effect.root(() => {
    live = hook();
  });
  flushSync();
  return { live, unmount };
}

beforeEach(() => vi.useFakeTimers({ now: new Date('2026-12-31T10:00:00.400Z') }));
afterEach(() => vi.useRealTimers());

it('waits until just after the next boundary, but never long', () => {
  expect(nextTick(400, 1000)).toBe(603);
  expect(nextTick(59_000, 60_000)).toBe(1003);
  expect(nextTick(0, 60_000)).toBe(10_000);
});

it('ticks at the start of each second', () => {
  const { live, unmount } = mount(useSeconds);
  vi.advanceTimersByTime(603);
  expect(live.ms % 1000).toBe(3);
  vi.advanceTimersByTime(30_000);
  expect(live.ms % 1000).toBe(3);
  unmount();
  expect(vi.getTimerCount()).toBe(0);
});

it('changes the minute clock only once per minute', () => {
  const { live, unmount } = mount(useMinutes);
  const before = live.ms;
  vi.advanceTimersByTime(59_000);
  expect(live.ms).toBe(before);
  vi.advanceTimersByTime(1000);
  expect(new Date(live.ms).getUTCMinutes()).toBe(1);
  unmount();
});

it('recovers quickly after the computer slept', () => {
  const { live, unmount } = mount(useMinutes);
  vi.setSystemTime(new Date('2026-12-31T14:22:30Z'));
  vi.advanceTimersByTime(10_000);
  expect(new Date(live.ms).getUTCHours()).toBe(14);
  unmount();
});

it('starts once, however often it ticks', () => {
  const listen = vi.spyOn(document, 'addEventListener');
  const { unmount } = mount(useSeconds);
  for (let i = 0; i < 5; i++) {
    vi.advanceTimersByTime(1000);
    flushSync();
  }
  expect(listen.mock.calls.filter(([type]) => type === 'visibilitychange')).toHaveLength(1);
  unmount();
});
