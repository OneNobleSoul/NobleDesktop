import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { call } from '$lib/ipc';
import { base64Encode } from '$lib/tools/encode';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { ClipText, CollectionName, SnippetPasted, StoredSnippet } from '$lib/types';
import ClipboardPanel from '../clipboard/ClipboardPanel.svelte';
import PalettePanel from '../palette/PalettePanel.svelte';
import { forget, remember, remembered } from './values';

const backend = vi.hoisted(() => ({
  sent: [] as [string, unknown][],
  snippets: [] as StoredSnippet[],
  paste: [] as (SnippetPasted | Error)[],
  clip: null as ClipText | null,
}));

vi.mock('$lib/ipc', async (original) => {
  const real = await original<typeof import('$lib/ipc')>();
  const call = async (name: string, args: object = {}) => {
    if (name === 'files_search') return [];
    if (name === 'snippet_clipboard') return backend.clip;
    if (!/^(snippet_|clip_paste|items_save)/.test(name)) return (real.call as (name: string, args: object) => Promise<unknown>)(name, args);
    backend.sent.push([name, args]);
    if (name !== 'snippet_paste') return {};
    const answer = backend.paste.shift() ?? { outcome: 'pasted', app: '' };
    if (answer instanceof Error) throw answer;
    return answer;
  };
  const items = (kind: CollectionName) => ({
    ...real.items(kind),
    ...(kind === 'snippets' && { list: async () => backend.snippets }),
    save: (item: unknown) => call('items_save', { kind, item }),
  });
  return { ...real, call, items };
});

const entry = (title: string, text: string, fields: string[] = []): StoredSnippet => ({ id: title, title, text64: base64Encode(text), keywords: '', fields, createdAt: 0, updatedAt: 0 });
const hide = vi.fn();
const settle = async (ms = 0) => {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
};
const focused = () => document.activeElement as HTMLInputElement;
const type = async (text: string) => {
  focused().value = text;
  focused().dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  await settle(200);
};
const press = async (key: string, extra: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra });
  focused().dispatchEvent(event);
  await settle(200);
  return event;
};
const fields = () => [...document.querySelectorAll<HTMLInputElement>('.fields input')];
const button = (text: string) => [...document.querySelectorAll('button')].find((b) => b.textContent?.trim() === text || b.getAttribute('aria-label') === text);
const pasted = () => backend.sent.filter(([name]) => name === 'snippet_paste').map(([, args]) => args);

let panel: ReturnType<typeof mount>;
const open = async (Panel: typeof PalettePanel | typeof ClipboardPanel) => {
  panel = mount(Panel, { target: document.body, props: { hide, pinned: false, setPinned: () => {} } });
  flushSync();
  await settle(300);
};
const find = async (title: string) => {
  await open(PalettePanel);
  await type(title);
  expect(document.querySelector('.selected .name')?.textContent?.slice(0, title.length)).toBe(title);
};

// The first call loads the sample data, which takes real time.
beforeAll(async () => void (await call('list_looks')));
beforeEach(() => {
  vi.useFakeTimers();
  localStorage.clear();
  Element.prototype.scrollIntoView ??= () => {};
  Element.prototype.scrollTo ??= (() => {}) as typeof Element.prototype.scrollTo;
  app.settings = defaultSettings();
  app.settings.modules.clipboard = true;
  setLanguage('en');
  backend.sent.length = 0;
  backend.paste.length = 0;
  backend.clip = null;
  backend.snippets = [
    entry('Qzbody', '{"a":"{{7*7}}","b":"${HOME}"}\n'),
    entry('Qzscan', 'nmap -p{port} {Ziel} {skip}', ['ziel', 'port']),
    entry('Qzclip', 'whois {clipboard}', ['clipboard']),
    entry('Qzlogin', 'login {passwort}', ['passwort']),
    entry('<img src=x onerror=alert(1)>', '<b>qzhtml</b>'),
  ];
  hide.mockClear();
  forget();
});
afterEach(async () => {
  await unmount(panel);
  vi.useRealTimers();
});

it('inserts a text without placeholders at once and unchanged', async () => {
  await find('Qzbody');
  await press('Enter');
  expect(pasted()).toEqual([{ text: '{"a":"{{7*7}}","b":"${HOME}"}\n', how: 'ask' }]);
  expect(hide).toHaveBeenCalledOnce();
});

it('asks for the values, goes from field to field and knows them the next time', async () => {
  await find('Qzscan');
  await press('Enter');
  expect(hide).not.toHaveBeenCalled();
  expect(pasted()).toEqual([]);
  expect([...document.querySelectorAll('.fields label')].map((l) => l.textContent)).toEqual(['port', 'ziel']);
  await type('80');
  await press('Enter');
  expect(focused()).toBe(fields()[1]);
  await type('{port}$&');
  expect(document.querySelector('pre')?.textContent).toBe('nmap -p80 {port}$& {skip}');
  await press('Enter');
  expect(pasted()).toEqual([{ text: 'nmap -p80 {port}$& {skip}', how: 'ask' }]);
  expect(hide).toHaveBeenCalledOnce();

  await unmount(panel);
  await find('Qzscan');
  await press('Enter');
  expect(fields().map((f) => f.value)).toEqual(['80', '{port}$&']);
  expect(JSON.stringify(localStorage)).not.toContain('{port}$&');
  button('Forget values')!.click();
  await settle();
  expect(fields().map((f) => f.value)).toEqual(['', '']);
  expect(remembered('port')).toBe('');
});

it('never inserts with an empty field', async () => {
  await find('Qzscan');
  await press('Enter');
  await press('Enter', { ctrlKey: true });
  expect(pasted()).toEqual([]);
  expect(document.querySelector('[role=alert]')?.textContent).toBe('Still empty');
  await type('80');
  await press('Enter', { ctrlKey: true });
  expect(focused()).toBe(fields()[1]);
  button('Insert')!.click();
  await settle();
  expect(pasted()).toEqual([]);
});

it('does nothing while Enter is held down', async () => {
  await find('Qzscan');
  await press('Enter', { repeat: true });
  expect(fields()).toEqual([]);
  await press('Enter');
  remember('port', '1');
  for (let i = 0; i < 4; i++) await press('Enter', { repeat: true });
  expect(focused()).toBe(fields()[0]);
  expect(pasted()).toEqual([]);
});

it('goes back with Esc without closing the palette, and never prints the page', async () => {
  await find('Qzscan');
  await press('Enter');
  expect((await press('p', { ctrlKey: true })).defaultPrevented).toBe(true);
  expect((await press('p')).defaultPrevented).toBe(false);
  expect(fields()).toHaveLength(2);
  expect((await press('Escape')).defaultPrevented).toBe(true);
  expect(fields()).toEqual([]);
  expect(focused().value).toBe('Qzscan');
});

it('asks before a terminal runs several lines', async () => {
  backend.snippets = [entry('Qzlines', 'cd {ordner}\nls\n', ['ordner'])];
  backend.paste = [{ outcome: 'ask', app: 'cmd.exe' }, { outcome: 'ask', app: 'cmd.exe' }];
  await find('Qzlines');
  await press('Enter');
  await type('/tmp');
  await press('Enter');
  const text = () => document.querySelector('[role=alertdialog] p')?.textContent;
  expect(text()).toBe('These are 2 lines. cmd.exe may run them at once.');
  expect(focused().textContent?.trim()).toBe('Copy only');
  expect((await press('Enter', { repeat: true })).defaultPrevented).toBe(true);
  await press('Escape');
  expect(text()).toBeUndefined();
  expect(focused()).toBe(fields()[0]);
  await press('Enter');
  button('Insert anyway')!.click();
  await settle();
  expect(pasted()).toEqual(['ask', 'ask', 'always'].map((how) => ({ text: 'cd /tmp\nls\n', how })));
  expect(hide).toHaveBeenCalledOnce();
});

it('asks for a text without fields too, and names control characters', async () => {
  backend.snippets = [entry('Qzraw', 'a\u001b[201~\nb')];
  backend.paste = [{ outcome: 'ask', app: 'PuTTY' }, { outcome: 'copied', app: '' }];
  await find('Qzraw');
  await press('Enter');
  expect(document.querySelector('[role=alertdialog] p')?.textContent).toBe('The text contains control characters. PuTTY may run them at once.');
  button('Copy only')!.click();
  await settle();
  expect(pasted().at(-1)).toMatchObject({ how: 'copy' });
  expect(document.querySelector('[role=status]')?.textContent?.trim()).toBe('Copied');
  await settle(600);
  expect(hide).toHaveBeenCalledOnce();
});

it('confirms a copy before it closes, also when a game does not allow more', async () => {
  backend.paste = [{ outcome: 'copied', app: '' }];
  await find('Qzbody');
  await press('Enter');
  expect(hide).not.toHaveBeenCalled();
  expect(document.querySelector('footer [role=status]')?.textContent).toBe('Copied');
  await press('Enter');
  expect(pasted()).toHaveLength(1);
  await settle(600);
  expect(hide).toHaveBeenCalledOnce();
});

it('copies with Ctrl+Enter, and then in the fields too', async () => {
  await find('Qzscan');
  await press('Enter', { ctrlKey: true });
  await type('1');
  await press('Enter');
  await type('2');
  await press('Enter');
  expect(pasted()).toEqual([{ text: 'nmap -p1 2 {skip}', how: 'copy' }]);
});

it('stays open after an error and can be tried again', async () => {
  backend.paste = [new Error('no')];
  await find('Qzbody');
  await press('Enter');
  expect(hide).not.toHaveBeenCalled();
  await press('Enter');
  expect(pasted()).toHaveLength(2);
  expect(hide).toHaveBeenCalledOnce();
});

it('takes the clipboard, and asks when it has no text', async () => {
  backend.clip = { text: 'example.org\r\n', secret: false };
  await find('Qzclip');
  await press('Enter');
  expect(pasted()).toEqual([{ text: 'whois example.org', how: 'ask' }]);

  await unmount(panel);
  backend.clip = null;
  await find('Qzclip');
  await press('Enter');
  expect(document.querySelector('small')?.textContent).toBe('There is no text in the clipboard.');
  await type('x');
  await press('Enter');
  expect(pasted().at(-1)).toEqual({ text: 'whois x', how: 'ask' });
  expect(remembered('clipboard')).toBe('');
});

it('shows a password as dots', async () => {
  await find('Qzlogin');
  await press('Enter');
  expect(fields()[0]!.type).toBe('password');
  await type('hunter2');
  expect(document.querySelector('pre')?.textContent).toBe('login ••••••••');
  await press('Enter');
  expect(pasted()).toEqual([{ text: 'login hunter2', how: 'ask' }]);
});

it('shows markup as text', async () => {
  await find('<img src=x onerror=alert(1)>');
  expect(document.querySelector('img, b')).toBeNull();
});

it('keeps the clipboard panel as it was without snippets', async () => {
  backend.snippets = [];
  await open(ClipboardPanel);
  expect(button('Text snippets')).toBeUndefined();
});

it('shows the snippets in the clipboard panel, with digits, Enter and the filters as the way back', async () => {
  await open(ClipboardPanel);
  const titles = () => [...document.querySelectorAll('[role=option] strong')].map((s) => s.textContent);
  button('Text snippets')!.click();
  await settle(200);
  expect(titles()).toEqual(['<img src=x onerror=alert(1)>', 'Qzbody', 'Qzclip', 'Qzlogin', 'Qzscan']);
  expect(button('Text snippets')!.getAttribute('aria-pressed')).toBe('true');
  expect(document.querySelectorAll('.filters [aria-pressed=true]')).toHaveLength(0);
  await press('2', { code: 'Digit2' });
  expect(pasted()).toHaveLength(1);
  await type('7*7');
  expect(titles()).toEqual(['Qzbody']);
  await press('Enter', { repeat: true });
  await press('Delete');
  await press('Enter');
  expect(pasted()).toHaveLength(2);
  expect(backend.sent.every(([name]) => name === 'snippet_paste')).toBe(true);
  await type('');
  document.querySelector<HTMLButtonElement>('.filters button')!.click();
  await settle(200);
  expect(button('Text snippets')!.getAttribute('aria-pressed')).toBe('false');
  expect(titles()).toEqual([]);
});
