import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '../defaults';
import type { Env, MonitorInfo } from '../types';
import { app } from './app.svelte';
import { refreshEnv, watchWorkArea } from './env.svelte';

const get = vi.hoisted(() => vi.fn());
vi.mock('../ipc', () => ({ call: get, on: () => () => {} }));

const monitor: MonitorInfo = { index: 0, name: 'A', x: 0, y: 0, width: 1920, height: 1080, scale: 1, primary: true, workX: 0, workY: 0, workWidth: 1920, workHeight: 1000 };
const env = (change: Partial<MonitorInfo> = {}): Env => ({ platform: 'windows', version: '1', osBuild: 1, dataDir: '', demo: false, monitors: [{ ...monitor, ...change }], workAreas: [] });
let stop: () => void;

beforeEach(() => {
  vi.useFakeTimers();
  app.settings = defaultSettings();
  app.env = env();
  get.mockReset().mockResolvedValue(env());
});
afterEach(() => {
  stop?.();
  delete document.documentElement.dataset.view;
});

it('follows a dock that reserves another edge', async () => {
  stop = $effect.root(watchWorkArea);
  flushSync();
  await vi.advanceTimersByTimeAsync(5000);
  expect(get).toHaveBeenCalledTimes(1);
  get.mockResolvedValue(env({ workY: 80 }));
  app.settings.appearance.dock.edge = 'top';
  flushSync();
  await vi.advanceTimersByTimeAsync(5000);
  expect(get).toHaveBeenCalledTimes(2);
  expect(app.env.monitors[0]!.workY).toBe(80);
  stop();
  app.settings.appearance.dock.edge = 'left';
  await vi.advanceTimersByTimeAsync(5000);
  expect(get).toHaveBeenCalledTimes(2);
});

it('does not ask again when other settings change', async () => {
  stop = $effect.root(watchWorkArea);
  flushSync();
  await vi.advanceTimersByTimeAsync(5000);
  // Every save and every broadcast brings a new settings object.
  app.settings = { ...defaultSettings(), language: 'en' };
  flushSync();
  await vi.advanceTimersByTimeAsync(5000);
  expect(get).toHaveBeenCalledTimes(1);
  const { dock } = defaultSettings();
  const changes = [{ autohide: !dock.autohide }, { reserve: !dock.reserve }, { screens: 'all' }, { screens: 'chosen' }, { screens: 'chosen', monitors: [0, 1] }] as const;
  for (const [i, change] of changes.entries()) {
    const times = i + 2;
    app.settings = { ...defaultSettings(), dock: { ...dock, ...change, monitors: 'monitors' in change ? [...change.monitors] : dock.monitors } };
    flushSync();
    await vi.advanceTimersByTimeAsync(5000);
    expect(get).toHaveBeenCalledTimes(times);
  }
});

it('notices when Windows reports another screen', async () => {
  const display = new EventTarget();
  vi.stubGlobal('screen', display);
  stop = $effect.root(watchWorkArea);
  flushSync();
  await vi.advanceTimersByTimeAsync(5000);
  display.dispatchEvent(new Event('change'));
  display.dispatchEvent(new Event('change'));
  await vi.advanceTimersByTimeAsync(5000);
  expect(get).toHaveBeenCalledTimes(2);
  vi.unstubAllGlobals();
});

it('leaves the monitors alone on the preview page and after an error', async () => {
  document.documentElement.dataset.view = 'preview';
  get.mockResolvedValue(env({ workX: 5 }));
  await refreshEnv();
  expect(app.env.monitors[0]!.workX).toBe(0);
  delete document.documentElement.dataset.view;
  vi.spyOn(console, 'error').mockImplementation(() => {});
  get.mockRejectedValue(new Error('gone'));
  await refreshEnv();
  expect(app.env.monitors[0]!.workX).toBe(0);
});
