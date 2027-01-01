import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { BlockerState } from '$lib/types';
import Blocker from './Blocker.svelte';

const PATH = 'C:\\Program Files\\NobleDesktop\\nobledesktop-hosts.exe';
const state = (active: string[], ready: boolean, helper = PATH): BlockerState => ({ active, needsApply: false, ready, helper });
const backend = vi.hoisted(() => ({
  state: (): Promise<unknown> => Promise.resolve(),
  apply: (_domains: string[]): Promise<unknown> => Promise.resolve(),
}));
vi.mock('$lib/ipc', () => ({
  call: (cmd: string, args: { domains: string[] }) => (cmd === 'blocker_state' ? backend.state() : cmd === 'blocker_apply' ? backend.apply(args.domains) : Promise.resolve(app.settings)),
  on: () => () => {},
}));

let page: ReturnType<typeof mount> | undefined;
async function settle(): Promise<string> {
  await new Promise((done) => setTimeout(done));
  flushSync();
  return document.body.textContent;
}
const open = (): Promise<string> => {
  page = mount(Blocker, { target: document.body });
  return settle();
};
const button = (name: string) => [...document.querySelectorAll('button')].find((b) => b.textContent === name);

beforeEach(() => {
  setLanguage('de');
  toasts.length = 0;
  app.settings = defaultSettings();
  app.settings.blocker.domains = ['example.org'];
  backend.state = () => Promise.resolve(state([], false));
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
});

it('claims nothing before Windows has answered', async () => {
  backend.state = () => new Promise(() => {});
  const text = await open();
  expect(text).toContain('Einen Moment');
  expect(text).not.toContain('Nichts gesperrt');
  expect(button('Liste sperren')).toBeUndefined();
});

it('can be asked again when the hosts file cannot be read', async () => {
  backend.state = () => Promise.reject(new Error('access denied'));
  const text = await open();
  expect(text).toContain('Stand unbekannt');
  expect(text).not.toContain('Nichts gesperrt');
  expect(text).not.toContain(PATH);
  backend.state = () => Promise.resolve(state(['example.org'], true));
  button('Nochmal versuchen')!.click();
  expect(await settle()).toContain('Eine Seite gesperrt');
});

it('tells which program Windows will ask about', async () => {
  expect(await open()).toContain(`Beim ersten Mal legt NobleDesktop dafür ein kleines Programm unter ${PATH} ab.`);
  backend.apply = (domains) => Promise.resolve(state(domains, true));
  button('Liste sperren')!.click();
  const text = await settle();
  expect(text).toContain(`muss unter „Weitere Details“ ${PATH} stehen`);
  expect(text).not.toContain('bleibt liegen');
  button('Alles freigeben')!.click();
  expect(await settle()).toContain('Das kleine Programm bleibt liegen');
  expect(button('Liste sperren')).toBeDefined();
});

it('asks Windows only once at a time', async () => {
  backend.state = () => Promise.resolve(state(['a.example'], true));
  let calls = 0;
  let answer = (_: BlockerState) => {};
  backend.apply = () => {
    calls++;
    return new Promise((done) => (answer = done));
  };
  await open();
  button('Alles freigeben')!.click();
  await settle();
  expect(button('Windows fragt nach')!.disabled).toBe(true);
  expect(button('Übernehmen')!.disabled).toBe(true);
  button('Übernehmen')!.click();
  await settle();
  expect(calls).toBe(1);
  answer(state([], true));
  await settle();
  expect(button('Liste sperren')!.disabled).toBe(false);
});

it('shows the real state again after the user said no', async () => {
  backend.apply = () => Promise.reject(new Error('cancelled'));
  await open();
  backend.state = () => Promise.resolve(state([], true));
  button('Liste sperren')!.click();
  const text = await settle();
  expect(text).toContain('Nichts gesperrt');
  expect(text).toContain('Weitere Details');
  expect(button('Liste sperren')!.disabled).toBe(false);
  expect(toasts).toEqual([]);
});

it('says nothing about the program where there is none', async () => {
  backend.state = () => Promise.resolve(state([], false, ''));
  expect(await open()).not.toContain('kleines Programm');
});
