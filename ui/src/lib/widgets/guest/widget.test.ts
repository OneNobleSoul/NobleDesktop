import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '../../components/toast.svelte';
import { defaultSettings } from '../../defaults';
import { app } from '../../state/app.svelte';
import { setLanguage } from '../../state/i18n.svelte';
import type { GuestWidget } from '../../types';
import { guests } from '../guests.svelte';
import WidgetFrame from '../WidgetFrame.svelte';

/** The commands of the backend, and what its events reach. */
const backend = vi.hoisted(() => ({
  commands: {} as Record<string, (args: never) => unknown>,
  handlers: new Map<string, Set<(payload: unknown) => void>>(),
}));
vi.mock('../../ipc', async (original) => ({
  ...(await original<typeof import('../../ipc')>()),
  isTauri: true,
  call: vi.fn(async (command: string, args: never) => backend.commands[command]?.(args)),
  on: (event: string, handler: (payload: unknown) => void) => {
    const all = backend.handlers.get(event) ?? new Set();
    backend.handlers.set(event, all.add(handler));
    return () => all.delete(handler);
  },
}));
const emit = (event: string, payload: unknown) => backend.handlers.get(event)?.forEach((handler) => handler(payload));

const sand = (fields: Partial<GuestWidget> = {}): GuestWidget => ({
  id: 'sand', kind: 'guest-sand', name: 'Sand', description: '', author: '', version: '1', size: { w: 200, h: 200 }, min: { w: 100, h: 100 }, max: { w: 400, h: 400 }, surface: true,
  options: [{ key: 'minutes', type: 'number', label: 'Minutes', default: 5, min: 1, max: 60 }], slot: 7, revision: 1, linked: false, broken: null, ...fields,
});
const settled = () => new Promise((done) => setTimeout(done, 30));
const shown = () => document.querySelector('.content')?.textContent?.trim();
const frame = () => document.querySelector('iframe');

let view: ReturnType<typeof mount> | undefined;
async function show(config: Record<string, unknown> = {}) {
  view = mount(WidgetFrame, { target: document.body, props: { widget: { id: 'w', kind: 'guest-sand', monitor: 0, x: 0, y: 0, w: 200, h: 200, config }, interactive: true, material: 'flat', radius: 12 } });
  // The widget is loaded only when it is needed.
  await vi.waitFor(() => expect(document.querySelector('iframe, .note')).not.toBeNull(), { timeout: 8000 });
  await settled();
}
/** What the page does first. Returns what it hears of the desk and lets it speak. */
async function start() {
  const page = frame()!.contentWindow!;
  const heard: Record<string, unknown>[] = [];
  const post = vi.spyOn(page, 'postMessage').mockImplementation(() => {});
  window.dispatchEvent(Object.assign(new Event('message'), { source: page, data: { noble: 1, type: 'hello' } }));
  const [, , ports] = post.mock.calls[0] as unknown as [unknown, string, MessagePort[]];
  ports[0]!.onmessage = ({ data }) => heard.push(data);
  await settled();
  return { heard, say: (data: unknown) => ports[0]!.postMessage(data) };
}

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  HTMLCanvasElement.prototype.getContext = (() => null) as never;
  vi.spyOn(console, 'error').mockImplementation(() => {});
  app.settings = defaultSettings();
  setLanguage('en');
  toasts.length = 0;
  Object.assign(guests, { known: true, supported: true, widgets: [sand()] });
  backend.commands = { guest_data: () => ({ n: 1 }) };
});
afterEach(async () => {
  if (view) await unmount(view);
  view = undefined;
  vi.restoreAllMocks();
});

it('shows the page of its slot and tells it only the options it knows', async () => {
  await show({ minutes: 900, secret: 'x' });
  expect(frame()!.getAttribute('src')).toBe('http://widget.w7.localhost/sand/index.html');
  expect(frame()!.getAttribute('sandbox')).toBe('allow-scripts');
  expect(frame()!.hasAttribute('inert')).toBe(true);
  const { heard } = await start();
  expect(heard.map((m) => m.type)).toEqual(['store', 'state', 'ping']);
  expect(heard[0]).toMatchObject({ value: { n: 1 } });
  expect(heard[1]).toMatchObject({ options: { minutes: 60 }, language: 'en', instance: 'w', paused: false });
  expect(heard[1]!.options).not.toHaveProperty('secret');
});

it('says why there is nothing to see', async () => {
  guests.supported = false;
  await show();
  expect(shown()).toContain('Custom widgets need WebView2 152 or newer.');
  guests.supported = true;
  guests.widgets = [];
  flushSync();
  expect(shown()).toBe('“sand” is not installed here.');
  guests.known = false;
  flushSync();
  expect(shown()).toBe('');
});

it('does not start while its data cannot be read, or it would write over them', async () => {
  backend.commands.guest_data = () => Promise.reject(new Error('locked'));
  await show();
  expect(frame()).toBeNull();
  expect(shown()).toContain('What this widget has stored cannot be read right now.');
  backend.commands.guest_data = () => null;
  document.querySelector('button')!.click();
  await settled();
  expect(frame()).not.toBeNull();
});

it('goes away when the desk halts it, and comes back with a new file', async () => {
  const stopped = vi.fn();
  backend.commands.guest_stopped = stopped;
  await show();
  emit('guest:flood', { id: 'other' });
  expect(frame()).not.toBeNull();
  emit('guest:flood', { id: 'sand' });
  flushSync();
  expect(frame()).toBeNull();
  expect(shown()).toContain('This widget asked for too much at once and was halted.');
  expect(stopped).toHaveBeenCalledExactlyOnceWith({ id: 'sand', reason: 'flood' });
  guests.widgets = [sand({ revision: 2 })];
  await settled();
  expect(frame()).not.toBeNull();
});

it('hears of its other places, but not of itself', async () => {
  await show();
  const { heard } = await start();
  emit('guest:data', { id: 'sand', instance: 'w', value: 1 });
  emit('guest:data', { id: 'other', instance: 'v', value: 2 });
  emit('guest:data', { id: 'sand', instance: 'v', value: 3 });
  await settled();
  expect(heard.filter((m) => m.type === 'store').map((m) => m.value)).toEqual([{ n: 1 }, 3]);
});

it('reports once that nothing can be stored, and not after it was removed', async () => {
  const save = vi.fn(() => Promise.reject(new Error('the disk is full')));
  backend.commands.save_guest_data = save;
  await show();
  const { say } = await start();
  for (const json of ['1', '2']) {
    say({ type: 'save', json });
    await settled();
  }
  await vi.waitFor(() => expect(save).toHaveBeenCalledTimes(2), { timeout: 2000 });
  await settled();
  expect(toasts.map((x) => x.text)).toEqual(['“Sand” could not store anything. The disk is full.']);
  toasts.length = 0;
  say({ type: 'save', json: '3' });
  await settled();
  guests.widgets = [];
  await settled();
  expect(save).toHaveBeenLastCalledWith({ id: 'sand', instance: 'w', value: 3 });
  expect(toasts).toHaveLength(0);
});

it('shows errors only to the one who is testing it', async () => {
  await show();
  (await start()).say({ type: 'error', text: '<b>nope</b>' });
  await settled();
  expect(shown()).toBe('');
  guests.widgets = [sand({ linked: true })];
  flushSync();
  expect(shown()).toBe('<b>nope</b>');
});
