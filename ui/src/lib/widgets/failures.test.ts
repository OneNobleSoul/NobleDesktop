import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import { defaultSettings } from '../defaults';
import { app } from '../state/app.svelte';
import WidgetFrame from './WidgetFrame.svelte';

vi.mock('../ipc', async (original) => {
  const real = await original<typeof import('../ipc')>();
  const broken = () => Promise.reject(new Error('backend is gone'));
  return { ...real, call: broken, items: (kind: Parameters<typeof real.items>[0]) => ({ ...real.items(kind), list: broken }) };
});

beforeAll(() => {
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  HTMLCanvasElement.prototype.getContext = (() => null) as never;
  vi.spyOn(console, 'error').mockImplementation(() => {});
});
afterEach(() => (document.body.innerHTML = ''));

it.each(['tasks', 'note', 'reminders', 'reading', 'clipboard', 'shelf', 'mixer', 'system', 'network', 'disks', 'media', 'focus', 'habits', 'water', 'board'])('%s explains a failure and offers another try', async (kind) => {
  const widget = { id: 'w', kind, monitor: 0, x: 0, y: 0, w: 300, h: 300, config: {} };
  app.settings = defaultSettings();
  app.settings.modules.board = true;
  const frame = mount(WidgetFrame, { target: document.body, props: { widget, interactive: true, material: 'flat', radius: 12 } });
  await vi.waitFor(() => {
    flushSync();
    expect(document.querySelector('.content')?.textContent).toMatch(/Noch einmal|Try again/);
  }, { timeout: 8000 });
  await unmount(frame);
});
