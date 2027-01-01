import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import type { Commands } from '$lib/ipc';
import { app } from '$lib/state/app.svelte';
import ClipboardPanel from './clipboard/ClipboardPanel.svelte';
import ShelfPanel from './shelf/ShelfPanel.svelte';

const call = vi.hoisted(() => vi.fn());
vi.mock('$lib/ipc', async (original) => {
  const real = await original<typeof import('$lib/ipc')>();
  const items = (kind: string) => ({ list: () => call('items_list', { kind }), remove: (id: string) => call('items_delete', { kind, id }), onChange: () => () => {} });
  return { ...real, call, items, on: () => () => {} };
});

const clip = (id: string) => ({ id, kind: 'text', text: id, image: '', width: 0, height: 0, sourceApp: '', pinned: false, createdAt: 0 });
const file = (id: string) => ({ id, name: id, path: `C:\\${id}`, isDir: false, size: 1, addedAt: 0, exists: true });
const answers: Partial<Record<keyof Commands, unknown>> = { clip_list: [clip('a'), clip('b')], items_list: [file('a'), file('b')] };
let panel: Record<string, unknown>;

beforeEach(() => {
  app.settings = defaultSettings();
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  call.mockReset().mockImplementation(async (command: keyof Commands) => answers[command]);
});
afterEach(() => unmount(panel));

const press = (target: Element, repeat: boolean): boolean => {
  const event = new KeyboardEvent('keydown', { key: 'Delete', repeat, bubbles: true, cancelable: true });
  target.dispatchEvent(event);
  return event.defaultPrevented;
};
const deleted = (command: string) => call.mock.calls.filter(([c]) => c === command).length;
const props = { hide: () => {}, pinned: false, setPinned: () => {} };

it('deletes one clip per press of the key', async () => {
  panel = mount(ClipboardPanel, { target: document.body, props });
  await vi.waitFor(() => {
    flushSync();
    expect(document.querySelectorAll('[role="option"]')).toHaveLength(2);
  });
  const input = document.querySelector('input')!;
  for (const repeat of [false, true, true]) expect(press(input, repeat)).toBe(true);
  expect(deleted('clip_delete')).toBe(1);
});

it('removes the chosen files of the shelf once per press of the key', async () => {
  panel = mount(ShelfPanel, { target: document.body, props });
  await vi.waitFor(() => {
    flushSync();
    expect(document.querySelectorAll('[role="option"]')).toHaveLength(2);
  });
  const tile = document.querySelector<HTMLElement>('[role="option"]')!;
  tile.focus();
  tile.dispatchEvent(new KeyboardEvent('keydown', { key: 'a', ctrlKey: true, bubbles: true }));
  for (const repeat of [false, true, true]) expect(press(tile, repeat)).toBe(true);
  expect(deleted('items_delete')).toBe(2);
});
