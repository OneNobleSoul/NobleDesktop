import { mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { flushSettings } from '$lib/state/app.svelte';
import TitleBar from '../TitleBar.svelte';
import { beforeClose, finishWork } from './closing';

const frame = vi.hoisted(() => ({ closing: undefined as (() => Promise<void>) | undefined }));
vi.mock('$lib/state/app.svelte', () => ({ flushSettings: vi.fn(async () => {}) }));
vi.mock('$lib/ipc', () => ({ isTauri: true }));
vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    isMaximized: async () => false,
    onResized: async () => () => {},
    onCloseRequested: async (handler: () => Promise<void>) => ((frame.closing = handler), () => (frame.closing = undefined)),
  }),
}));

beforeEach(() => void vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

it('waits for open work and for the settings', async () => {
  let end!: () => void;
  const stop = beforeClose(() => new Promise<void>((r) => (end = r)));
  const done = vi.fn();
  void finishWork().then(done);
  await vi.advanceTimersByTimeAsync(100);
  expect(flushSettings).toHaveBeenCalled();
  expect(done).not.toHaveBeenCalled();
  end();
  await vi.advanceTimersByTimeAsync(0);
  expect(done).toHaveBeenCalled();
  stop();
});

it('lets the window close when work fails or never ends', async () => {
  const stops = [
    beforeClose(() => Promise.reject(new Error('no'))),
    beforeClose(() => { throw new Error('no'); }),
    beforeClose(() => new Promise(() => {})),
  ];
  const done = vi.fn();
  void finishWork().then(done);
  await vi.advanceTimersByTimeAsync(1999);
  expect(done).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(1);
  expect(done).toHaveBeenCalled();
  stops.forEach((stop) => stop());
});

it('runs whenever Windows asks the hub to close', async () => {
  const bar = mount(TitleBar, { target: document.body });
  await vi.waitFor(() => expect(frame.closing).toBeDefined());
  const job = vi.fn(async () => {});
  const stop = beforeClose(job);
  await frame.closing!();
  expect(job).toHaveBeenCalledOnce();
  stop();
  await unmount(bar);
  await vi.waitFor(() => expect(frame.closing).toBeUndefined());
});
