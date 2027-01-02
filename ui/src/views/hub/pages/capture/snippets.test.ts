import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { base64Encode } from '$lib/tools/encode';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { StoredSnippet } from '$lib/types';
import Snippets from './Snippets.svelte';

const backend = vi.hoisted(() => ({ list: [] as StoredSnippet[], saved: [] as Partial<StoredSnippet>[], removed: [] as string[], imported: { added: 0, known: 0 } as unknown, problem: '', changed: new Set<() => void>() }));
vi.mock('$lib/ipc', () => ({
  isTauri: false,
  on: () => () => {},
  call: async (name: string) => (name === 'snippets_import' ? backend.imported : name === 'snippets_export' ? 'C:\\x.json' : undefined),
  items: () => ({
    list: async () => {
      if (backend.problem) throw new Error(backend.problem);
      return backend.list;
    },
    save: async (item: Partial<StoredSnippet>) => void backend.saved.push(item),
    remove: async (id: string) => void backend.removed.push(id),
    onChange: (run: () => void) => (backend.changed.add(run), () => backend.changed.delete(run)),
  }),
}));

const entry = (title: string, text: string, fields: string[] = []): StoredSnippet => ({ id: title, title, text64: base64Encode(text), keywords: '', fields, createdAt: 1, updatedAt: 1 });
const settle = async () => {
  for (let i = 0; i < 3; i++) await new Promise((r) => setTimeout(r));
  flushSync();
};
const button = (label: string) => [...document.querySelectorAll('button')].find((b) => b.ariaLabel === label || b.textContent?.trim() === label || b.querySelector('strong')?.textContent === label)!;
const press = async (label: string) => {
  button(label).click();
  await settle();
};
const write = async (element: HTMLInputElement | HTMLTextAreaElement, text: string) => {
  element.value = text;
  element.dispatchEvent(new Event('input', { bubbles: true }));
  await settle();
};
const title = () => document.querySelector<HTMLInputElement>('dialog input')!;
const text = () => document.querySelector<HTMLTextAreaElement>('dialog textarea')!;
const names = (on: boolean) => [...document.querySelectorAll(`dialog .names [aria-pressed=${on}]`)].map((b) => b.textContent?.trim());

let page: Record<string, unknown>;
const open = async () => {
  page = mount(Snippets, { target: document.body });
  await settle();
};
beforeEach(() => {
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };
  setLanguage('de');
  app.settings = { ...defaultSettings(), language: 'de' };
  Object.assign(backend, { list: [], saved: [], removed: [], problem: '', imported: null });
  toasts.length = 0;
});
afterEach(() => unmount(page));

// Has to be the first: after that the page keeps what it has loaded once.
it('does not pretend to be empty when the list cannot be read', async () => {
  backend.problem = 'broken';
  await open();
  expect(document.querySelector('[role=alert]')?.textContent).toBe('Die Textbausteine lassen sich nicht laden: broken');
  expect(document.body.textContent).not.toContain('Noch keine Textbausteine');
});

it('saves a new snippet with the names that look like placeholders', async () => {
  await open();
  expect(document.body.textContent).toContain('Noch keine Textbausteine');
  await press('Neuer Baustein');
  expect(button('Speichern').disabled).toBe(true);
  await write(title(), ' Portscan ');
  await write(text(), 'nmap {Ziel} ${HOME} {{7*7}} HTB{flag} {skip}\n');
  expect(names(true)).toEqual(['{ziel}', '{skip}']);
  expect(names(false)).toEqual(['{flag}']);
  await press('{skip}');
  await write(text(), 'nmap {Ziel} ${HOME} {{7*7}} HTB{flag} {skip} {port}\n');
  expect(names(true)).toEqual(['{ziel}', '{port}']);
  await press('Speichern');
  expect(backend.saved).toEqual([{ title: 'Portscan', text64: base64Encode('nmap {Ziel} ${HOME} {{7*7}} HTB{flag} {skip} {port}\n'), keywords: '', fields: ['ziel', 'port'] }]);
  expect(document.querySelector('dialog')).toBeNull();
});

it('keeps what was decided earlier, and the id', async () => {
  backend.list = [entry('Alt', '{a} {b}', ['b'])];
  await open();
  await press('Alt');
  expect([names(true), names(false)]).toEqual([['{b}'], ['{a}']]);
  await press('Speichern');
  expect(backend.saved).toMatchObject([{ id: 'Alt', fields: ['b'] }]);
});

it('does not save too much, and says why', async () => {
  await open();
  await press('Neuer Baustein');
  await write(title(), 'x');
  await write(text(), 'abcdefghijklm'.split('').map((c) => `{${c}}`).join(' '));
  expect(document.querySelector('dialog [role=alert]')?.textContent).toBe('Mehr als 12 Platzhalter gehen nicht.');
  expect(button('Speichern').disabled).toBe(true);
  await press('{m}');
  expect(button('Speichern').disabled).toBe(false);
  await write(text(), '🦊'.repeat(20_000));
  expect(button('Speichern').disabled).toBe(false);
  await write(text(), 'x'.repeat(20_001));
  expect(document.querySelector('dialog [role=alert]')?.textContent).toBe('Höchstens 20.000 Zeichen gehen.');
  expect(button('Speichern').disabled).toBe(true);
});

it('asks before changes are lost', async () => {
  await open();
  await press('Neuer Baustein');
  await press('Abbrechen');
  expect(document.querySelector('dialog')).toBeNull();
  await press('Neuer Baustein');
  await write(title(), 'x');
  await press('Abbrechen');
  expect(document.body.textContent).toContain('Änderungen verwerfen?');
  await press('Verwerfen');
  expect(document.querySelector('dialog')).toBeNull();
  expect(backend.saved).toEqual([]);
});

it('brings a deleted snippet back as it was', async () => {
  backend.list = [entry('Alt', '{a}\t🦊', ['a'])];
  await open();
  await press('Alt löschen');
  expect(backend.removed).toEqual(['Alt']);
  toasts.at(-1)!.action!.run();
  await settle();
  expect(backend.saved).toEqual(backend.list);
});

it('tells the result of an import, but nothing after a cancelled one', async () => {
  await open();
  await press('Importieren');
  expect(toasts).toHaveLength(0);
  backend.imported = { added: 2, known: 1, skipped: 0 };
  await press('Importieren');
  expect(toasts.at(-1)?.text).toBe('Hinzugefügt: 2, schon da: 1');
  backend.imported = { added: 2, known: 0, skipped: 3 };
  await press('Importieren');
  expect(toasts.at(-1)?.text).toBe('Hinzugefügt: 2, schon da: 0, nicht brauchbar: 3');
  backend.imported = { added: 0, known: 0, skipped: 3 };
  await press('Importieren');
  expect(toasts.at(-1)?.text).toBe('In dieser Datei ist kein brauchbarer Baustein.');
});

it('searches only in a longer list', async () => {
  backend.list = Array.from({ length: 7 }, (_, i) => entry(`Nr ${i}`, 'x'));
  await open();
  expect(document.querySelector('input')).toBeNull();
  await unmount(page);
  backend.list = [...backend.list, entry('Portscan', 'nmap')];
  await open();
  await write(document.querySelector('input')!, 'nmap');
  expect([...document.querySelectorAll('li strong')].map((s) => s.textContent)).toEqual(['Portscan']);
});
