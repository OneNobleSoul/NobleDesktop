import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { call } from '$lib/ipc';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { CollectionName, FileHit } from '$lib/types';
import PalettePanel from './PalettePanel.svelte';

const backend = vi.hoisted(() => ({ sent: [] as [string, unknown][], files: [] as FileHit[], gone: new Set<string>(), looksAfter: 0 }));

vi.mock('$lib/ipc', async (original) => {
  const real = await original<typeof import('$lib/ipc')>();
  const call = async (name: string, args: { query?: string; path?: string } = {}) => {
    if (name === 'files_search') {
      await new Promise((done) => setTimeout(done, 20));
      return backend.files.filter((f) => f.name.includes(args.query!));
    }
    if (name === 'list_looks' && backend.looksAfter) await new Promise((done) => setTimeout(done, backend.looksAfter));
    if (!/^(file_|reveal_|items_save|apply_look|undo_look)/.test(name)) return real.call(name as 'files_state');
    backend.sent.push([name, args]);
    if (backend.gone.has(args.path!)) throw new Error(`${args.path} does not exist`);
    return {};
  };
  const items = (kind: CollectionName) => ({ ...real.items(kind), save: (item: unknown) => call('items_save', { kind, item } as object) });
  return { ...real, call, items };
});

const file = (name: string): FileHit => ({ name, path: `C:\\Docs\\${name}`, kind: 'document', size: 10, modifiedAt: 1 });
const hide = vi.fn();
const input = () => document.querySelector('input')!;
const settle = async (ms = 0) => {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
};
const type = async (text: string, ms = 0) => {
  input().value = text;
  input().dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  await settle(ms);
};
const press = async (key: string, extra: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra });
  input().dispatchEvent(event);
  await settle(200);
  return event;
};
const selected = () => document.querySelector('.selected strong')?.textContent;

let panel: ReturnType<typeof mount>;
const open = async () => {
  panel = mount(PalettePanel, { target: document.body, props: { hide, pinned: false, setPinned: () => {} } });
  flushSync();
  await settle(50);
};
// The first call loads the sample data, which takes real time.
beforeAll(async () => void (await call('list_looks')));
beforeEach(async () => {
  vi.useFakeTimers();
  localStorage.clear();
  Element.prototype.scrollIntoView ??= () => {};
  Element.prototype.scrollTo ??= (() => {}) as typeof Element.prototype.scrollTo;
  app.settings = defaultSettings();
  setLanguage('en');
  backend.sent.length = 0;
  backend.gone.clear();
  backend.files = [file('qzx plan.pdf'), file('qzx list.pdf')];
  backend.looksAfter = 0;
  hide.mockClear();
  await open();
});
afterEach(async () => {
  await unmount(panel);
  vi.useRealTimers();
});

it('opens the file when Enter comes before the answer of the index', async () => {
  await type('qzx');
  await press('Enter');
  expect(backend.sent).toEqual([['file_open', { path: 'C:\\Docs\\qzx plan.pdf' }]]);
  expect(hide).toHaveBeenCalled();
});

it('saves what no file is called', async () => {
  await type('buy milk qqq');
  await press('Enter');
  expect(backend.sent).toMatchObject([['items_save', { kind: 'tasks', item: { title: 'buy milk qqq' } }]]);
});

it('shows the file in its folder and keeps the arrows on the list', async () => {
  await type('qzx', 200);
  await press('ArrowDown');
  await press('Enter', { ctrlKey: true });
  expect(backend.sent).toEqual([['reveal_path', { path: 'C:\\Docs\\qzx list.pdf' }]]);
});

it('copies the path and confirms it before it closes', async () => {
  const writeText = vi.fn(async () => {});
  vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } });
  await type('qzx', 200);
  await press('p', { ctrlKey: true });
  expect(writeText).toHaveBeenCalledWith('C:\\Docs\\qzx plan.pdf');
  expect(document.querySelector('footer [role=status]')?.textContent).toBe('Copied');
  expect(hide).not.toHaveBeenCalled();
  await settle(600);
  expect(hide).toHaveBeenCalled();
  vi.unstubAllGlobals();
});

it('stays open after a file that is gone and selects the next one', async () => {
  backend.gone.add('C:\\Docs\\qzx plan.pdf');
  await type('qzx', 200);
  await press('Enter');
  expect(hide).not.toHaveBeenCalled();
  expect(selected()).toBe('qzx list.pdf');
});

it('ignores a key that is held down', async () => {
  await type('qzx', 200);
  await press('Enter', { repeat: true });
  expect(backend.sent).toEqual([]);
});

it('filters with Tab and with numbers, and starts over with an empty field', async () => {
  const checked = () => document.querySelector('[role=radio][aria-checked=true]')?.textContent;
  await type('qzx', 200);
  await press('Tab');
  expect(checked()).toBe('Files');
  await press('Tab', { shiftKey: true });
  expect(checked()).toBe('Everything');
  await press('4', { ctrlKey: true, code: 'Digit4' });
  expect(checked()).toBe('Pictures');
  await type('', 200);
  await type('qzx', 200);
  expect(checked()).toBe('Everything');
});

it('never lets the web view print or save the page', async () => {
  await type('dock', 200);
  expect((await press('p', { ctrlKey: true })).defaultPrevented).toBe(true);
  expect((await press('s', { ctrlKey: true })).defaultPrevented).toBe(true);
  expect((await press('a', { ctrlKey: true })).defaultPrevented).toBe(false);
  expect(backend.sent).toEqual([]);
});

it('opens the file and leaves the look alone when both have the same name', async () => {
  backend.files = [file('arena.png')];
  await type('arena');
  await press('Enter');
  expect(backend.sent).toEqual([['file_open', { path: 'C:\\Docs\\arena.png' }]]);
});

it('applies a look, offers the way back and closes with the next Enter', async () => {
  const keys = () => [...document.querySelectorAll('footer button')].map((b) => b.textContent);
  await type('arena', 200);
  await press('Enter');
  expect(backend.sent).toEqual([['apply_look', { id: 'arena', keep: [] }]]);
  expect(keys()).toEqual(['Is active', 'Ctrl ZUndo']);
  expect(hide).not.toHaveBeenCalled();
  await press('z', { ctrlKey: true });
  expect(backend.sent.at(-1)?.[0]).toBe('undo_look');
  expect(keys()).toEqual(['EnterApply']);
  await press('Enter');
  await press('Enter');
  expect(backend.sent.map(([name]) => name)).toEqual(['apply_look', 'undo_look', 'apply_look']);
  expect(hide).toHaveBeenCalledOnce();
});

it('takes nothing for a task before everything is loaded', async () => {
  await unmount(panel);
  backend.looksAfter = 1000;
  await open();
  await type('arena');
  await press('Enter');
  await press('Enter');
  expect(backend.sent).toEqual([]);
  await settle(1000);
  expect(backend.sent).toEqual([['apply_look', { id: 'arena', keep: [] }]]);
});

it('forgets an early Enter when the text changes', async () => {
  await unmount(panel);
  backend.looksAfter = 1000;
  await open();
  await type('arena');
  await press('Enter');
  await type('arena tickets', 1000);
  expect(backend.sent).toEqual([]);
});

it('asks for one more letter instead of claiming there is no match', async () => {
  await type('qzx', 200);
  await press('4', { ctrlKey: true, code: 'Digit4' });
  await type('q', 200);
  expect(document.querySelector('.none')?.textContent).toBe('One more letter');
});

it('offers the way back for the suggested next look as well', async () => {
  await press('ArrowDown');
  await press('Enter');
  expect(backend.sent).toMatchObject([['apply_look', { keep: [] }]]);
  await press('z', { ctrlKey: true });
  expect(backend.sent.at(-1)?.[0]).toBe('undo_look');
});

it('does not take a file name for a look while the folders are being read', async () => {
  await settle(200);
  const emit = (window as unknown as { __noble: { emit: (event: string, payload: unknown) => void } }).__noble.emit;
  emit('files', { ready: false, scanning: true, full: false, count: 0, scannedAt: 0, folders: [] });
  await type('arena', 200);
  await press('Enter');
  expect(backend.sent).toEqual([]);
  await press('ArrowDown');
  await press('ArrowUp');
  await press('Enter');
  expect(backend.sent).toEqual([['apply_look', { id: 'arena', keep: [] }]]);
});
