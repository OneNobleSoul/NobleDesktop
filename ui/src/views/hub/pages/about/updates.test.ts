import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { update } from '$lib/state/update.svelte';
import type { UpdateState } from '$lib/types';
import { open } from '../../state/hub.svelte';
import Updates from './Updates.svelte';

const backend = vi.hoisted(() => ({ calls: [] as [string, unknown][], error: '' }));
vi.mock('$lib/ipc', () => ({
  call: async (cmd: string, args: unknown) => {
    backend.calls.push([cmd, args]);
    if (backend.error) throw new Error(backend.error);
  },
  on: () => () => {},
}));

const nothing: UpdateState = { version: '', canInstall: false, page: '', checkedAt: 0, step: 'idle' };
const found: UpdateState = { version: '9.1.0', canInstall: true, page: 'https://example.org/v9.1.0', checkedAt: 1, step: 'idle' };
let section: ReturnType<typeof mount>;
const show = (state: UpdateState) => {
  Object.assign(update, state);
  flushSync();
};
const status = () => document.querySelector('[role="status"]')!.textContent;
const buttons = () => [...document.querySelectorAll('button')].map((b) => b.textContent.trim());
const press = async (label: string) => {
  [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === label)!.click();
  await new Promise((done) => setTimeout(done));
  flushSync();
};

beforeEach(() => {
  setLanguage('de');
  Object.assign(update, nothing);
  backend.calls.length = toasts.length = 0;
  backend.error = '';
  section = mount(Updates, { target: document.body });
});
afterEach(() => unmount(section));

it('asks nobody by itself and says what it knows', () => {
  expect(status()).toBe('Noch nicht nach Updates gesucht.');
  expect(buttons()).toEqual(['Jetzt suchen']);
  show({ ...nothing, checkedAt: new Date(2026, 11, 30, 9, 5).getTime() });
  expect(status()).toMatch(/^Du hast die neueste Version\. Zuletzt geprüft: 30\.12\.2026, 09:05/);
  expect(backend.calls).toEqual([]);
});

it('asks once when the quick search opens the page for that', async () => {
  open('about', { tab: 'check' });
  await new Promise((done) => setTimeout(done));
  expect(backend.calls).toEqual([['update_check', undefined]]);
  open('about');
  await new Promise((done) => setTimeout(done));
  expect(backend.calls).toHaveLength(1);
});

it('installs only what has a signature, otherwise it shows the page', async () => {
  show(found);
  expect(status()).toBe('Version 9.1.0 ist da.');
  expect(buttons()).toEqual(['Installieren', 'Was ist neu?', 'Jetzt suchen']);
  expect(document.body.textContent).toContain('NobleDesktop schließt sich dafür kurz');
  await press('Installieren');
  show({ ...found, canInstall: false });
  expect(buttons()).toEqual(['Zur Downloadseite', 'Jetzt suchen']);
  expect(document.body.textContent).not.toContain('schließt sich');
  await press('Zur Downloadseite');
  expect(backend.calls).toEqual([['update_install', undefined], ['open_url', { url: found.page }]]);
});

it('allows nothing else while something is running', () => {
  for (const [step, text] of [['checking', 'Sucht nach Updates'], ['downloading', 'Update wird geladen und geprüft'], ['starting', 'Update wird gestartet']] as const) {
    show({ ...found, step });
    expect(status()).toBe(text);
    const open = [...document.querySelectorAll('button')].filter((b) => !b.disabled).map((b) => b.textContent.trim());
    expect(open).toEqual(['Was ist neu?']);
  }
});

it('takes a missing release as an answer and everything else as an error', async () => {
  backend.error = 'no release has been published yet';
  await press('Jetzt suchen');
  expect(status()).toBe('Es gibt noch keine Veröffentlichung.');
  expect(toasts).toHaveLength(0);
  backend.error = 'GitHub cannot be reached';
  await press('Jetzt suchen');
  expect(status()).toBe('Noch nicht nach Updates gesucht.');
  expect(toasts.map((t) => t.text)).toEqual(['GitHub ist gerade nicht erreichbar.']);
});
