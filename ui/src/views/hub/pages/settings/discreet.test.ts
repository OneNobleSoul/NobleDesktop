import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { DiscreetState, Env } from '$lib/types';
import { windowNames } from './discreet';
import Discreet from './Discreet.svelte';

const backend = vi.hoisted(() => ({ calls: [] as [string, unknown][], answers: {} as Record<string, () => unknown>, events: {} as Record<string, (value: unknown) => void> }));
vi.mock('$lib/ipc', () => ({
  call: async (cmd: string, args: unknown) => {
    backend.calls.push([cmd, args]);
    return backend.answers[cmd]?.();
  },
  on: (event: string, listen: (value: unknown) => void) => ((backend.events[event] = listen), () => {}),
}));

const off: DiscreetState = { status: 'off', reason: null, app: '', hidden: [], proven: true };
let card: ReturnType<typeof mount> | undefined;
const settle = async () => {
  await new Promise((done) => setTimeout(done));
  flushSync();
};
const open = async (state: Partial<DiscreetState>, osBuild = 26100) => {
  app.env = { version: '1', osBuild } as Env;
  backend.answers.discreet_state = () => ({ ...off, ...state });
  card = mount(Discreet, { target: document.body });
  await settle();
};
const warning = () => document.querySelector('[role="note"] p')?.textContent ?? '';
const toggle = () => document.querySelector<HTMLButtonElement>('[role="switch"]')!;
const press = async (label: string) => {
  [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === label)!.click();
  await settle();
};

beforeEach(() => {
  setLanguage('en');
  app.settings = defaultSettings();
  [backend.calls.length, backend.answers] = [0, {}];
});
afterEach(async () => {
  if (card) await unmount(card);
  card = undefined;
});

it('names every kind of window once', () => {
  expect(windowNames(['desk-1', 'desk-2', 'overlay-0', 'message-own-3', 'hub'])).toBe('Widgets, Companion and effects, Messages, this window');
  expect(windowNames(['den-0', 'den-1'])).toBe('Companion');
  expect(windowNames(['dock-0', 'dock-1', 'beside-1', 'shot-a1b2'])).toBe('Dock, Second screen, Screenshot');
  expect(windowNames(['something-new'])).toBe('');
});

it('tells why the mode does not work here', async () => {
  await open({ status: 'unsupported', proven: false }, 18363);
  expect(warning()).toContain('version 2004');
  expect(toggle().disabled).toBe(true);
});

it('blames Remote Desktop only when Windows is new enough', async () => {
  await open({ status: 'unsupported' }, 19041);
  expect(warning()).toContain('Remote Desktop');
});

it('says which windows stay hidden, and follows the event', async () => {
  await open({ status: 'partly', reason: 'manual', hidden: ['island'] });
  expect(warning()).toContain('Island');
  expect(toggle().getAttribute('aria-checked')).toBe('true');
  backend.events.discreet!(off);
  flushSync();
  expect([warning(), toggle().getAttribute('aria-checked')]).toEqual(['', 'false']);
});

it('switches off what a call has switched on', async () => {
  await open({ status: 'on', reason: 'call', app: 'Discord' });
  expect(document.body.textContent).toContain('Discord uses the microphone');
  backend.answers.discreet_set = () => off;
  toggle().click();
  await settle();
  expect(backend.calls).toContainEqual(['discreet_set', { on: false }]);
  expect(toggle().getAttribute('aria-checked')).toBe('false');
});

it('names the game that has switched it on', async () => {
  await open({ status: 'on', reason: 'game', app: 'VALORANT' });
  expect(document.body.textContent).toContain('On while VALORANT runs.');
});

it('can ask again after an error', async () => {
  vi.spyOn(console, 'info').mockImplementation(() => {});
  backend.answers.discreet_state = () => { throw new Error('access denied'); };
  card = mount(Discreet, { target: document.body });
  await settle();
  expect(warning()).toContain('cannot be read');
  expect(toggle().disabled).toBe(true);
  backend.answers.discreet_state = () => off;
  await press('Try again');
  expect([warning(), toggle().disabled]).toEqual(['', false]);
});
