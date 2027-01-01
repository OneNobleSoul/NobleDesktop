import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import type { Commands } from '$lib/ipc';
import { app, flushSettings } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { DesktopItem } from '$lib/types';
import DesktopPanel from './DesktopPanel.svelte';

const call = vi.hoisted(() => vi.fn());
vi.mock('$lib/ipc', async (original) => ({ ...(await original<typeof import('$lib/ipc')>()), call, on: () => () => {} }));

const item = (name: string, kind: DesktopItem['kind'], path = `C:\\Desktop\\${name}`): DesktopItem => ({ name, kind, path });
const LIST = [...['Alpha', 'Beta', 'Gamma', 'Delta', 'Epsilon', 'Zeta'].map((name) => item(name, 'folder')), item('Paint', 'program', 'C:\\Desktop\\Paint.lnk'), item('Plan.pdf', 'file')];
let answers: Partial<Record<keyof Commands, () => unknown>>;
const hide = vi.fn();
let panel: Record<string, unknown>;

const settle = async () => {
  await new Promise((done) => setTimeout(done));
  flushSync();
};
const open = async () => {
  panel = mount(DesktopPanel, { target: document.body, props: { hide, pinned: false, setPinned: () => {} } });
  flushSync();
  await settle();
};
const input = () => document.querySelector('input')!;
const names = () => [...document.querySelectorAll('[role=option]')].map((x) => x.textContent!.trim());
const option = (name: string) => [...document.querySelectorAll<HTMLElement>('[role=option]')].find((x) => x.textContent!.trim() === name)!;
const entry = (name: string) => [...document.querySelectorAll<HTMLElement>('[role=menuitem]')].find((x) => x.textContent!.trim() === name);
const type = (text: string) => {
  input().value = text;
  input().dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
};
const press = async (key: string, extra: KeyboardEventInit = {}) => {
  document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra }));
  await settle();
};
const sent = () => call.mock.calls.filter(([c]) => !['desktop_items', 'app_icon', 'patch_settings'].includes(c));

beforeEach(() => {
  app.settings = defaultSettings();
  setLanguage('en');
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  Element.prototype.scrollTo ??= (() => {}) as typeof Element.prototype.scrollTo;
  answers = { desktop_items: () => LIST, app_icon: () => '', patch_settings: () => app.settings };
  call.mockReset().mockImplementation(async (command: keyof Commands) => answers[command]?.());
  hide.mockClear();
  toasts.length = 0;
});
afterEach(async () => {
  unmount(panel);
  // Otherwise a change is saved in the middle of the next test.
  await flushSettings();
});

it('opens with one click, and only once with two', async () => {
  await open();
  expect(names()).toEqual(['Recycle Bin', ...LIST.map((x) => x.name)]);
  option('Plan.pdf').click();
  option('Plan.pdf').click();
  await settle();
  expect(sent()).toEqual([['file_open', { path: 'C:\\Desktop\\Plan.pdf' }]]);
  expect(hide).toHaveBeenCalledTimes(1);
});

it('opens the recycle bin with its own command', async () => {
  await open();
  option('Recycle Bin').click();
  await settle();
  expect(sent()).toEqual([['recycle_bin_open']]);
});

it('filters while typing, and Enter takes the first match', async () => {
  await open();
  await press('Enter');
  expect(sent()).toEqual([]);
  type('pla');
  expect(names()).toEqual(['Plan.pdf']);
  await press('Enter', { repeat: true });
  expect(sent()).toEqual([]);
  await press('Enter', { ctrlKey: true });
  expect(sent()).toEqual([['reveal_path', { path: 'C:\\Desktop\\Plan.pdf' }]]);
  type('xyz');
  expect(document.querySelector('h2')?.textContent).toBe('Nothing found');
});

it('leads the arrows through the grid and typing back to the field', async () => {
  await open();
  const here = () => document.activeElement?.textContent?.trim();
  await press('ArrowDown');
  expect(here()).toBe('Recycle Bin');
  await press('ArrowRight');
  await press('ArrowDown');
  expect(here()).toBe('Paint');
  await press('ArrowUp');
  expect(here()).toBe('Alpha');
  await press('ArrowUp');
  expect(document.activeElement).toBe(input());
  await press('ArrowDown');
  await press('b');
  expect(document.activeElement).toBe(input());
});

it('pins a program from its menu, which offers it only once', async () => {
  await open();
  const menu = async () => {
    option('Paint').dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
    await settle();
  };
  await menu();
  entry('Pin to the dock')!.click();
  await settle();
  expect(app.settings.dock.pinned).toMatchObject([{ name: 'Paint', target: 'C:\\Desktop\\Paint.lnk' }]);
  expect(document.activeElement).toBe(option('Paint'));
  await menu();
  expect(entry('Pin to the dock')).toBeUndefined();
  entry('Show in folder')!.click();
  await settle();
  expect(sent()).toEqual([['reveal_path', { path: 'C:\\Desktop\\Paint.lnk' }]]);
});

it('says that it reads while a folder in the network takes its time', async () => {
  let done!: (list: DesktopItem[]) => void;
  answers.desktop_items = () => new Promise((resolve) => (done = resolve));
  await open();
  expect(document.querySelector('[role=status]')?.textContent).toBe('Reading the desktop.');
  done(LIST);
  await settle();
  expect(document.querySelector('[role=status]')).toBeNull();
  expect(names()).toHaveLength(LIST.length + 1);
});

it('says why the desktop cannot be read and tries again', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  answers.desktop_items = () => Promise.reject(new Error('read_dir failed (0x80070005)'));
  await open();
  expect(document.querySelector('[role=status]')?.textContent).toContain('Windows denied access.');
  answers.desktop_items = () => [];
  document.querySelector<HTMLElement>('[role=status] button')!.click();
  await settle();
  expect(document.querySelector('h2')?.textContent).toBe('Your desktop is empty');
  expect(names()).toEqual(['Recycle Bin']);
});

it('stays open and reads again when something is gone', async () => {
  await open();
  answers.file_open = () => Promise.reject(new Error('C:\\Desktop\\Plan.pdf does not exist'));
  answers.desktop_items = () => LIST.slice(0, -1);
  option('Plan.pdf').click();
  await settle();
  await settle();
  expect(toasts.map((x) => x.text)).toEqual(['This no longer exists.']);
  expect(hide).not.toHaveBeenCalled();
  expect(names()).not.toContain('Plan.pdf');
});
