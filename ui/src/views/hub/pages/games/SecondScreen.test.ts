import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { BesideState, Env, Settings } from '$lib/types';
import SecondScreen from './SecondScreen.svelte';

const mocks = vi.hoisted(() => ({ call: vi.fn<(cmd: string, args?: unknown) => Promise<unknown>>(), tell: undefined as ((state: unknown) => void) | undefined }));
vi.mock('$lib/ipc', () => ({
  isTauri: false,
  on: (event: string, handler: (state: unknown) => void) => {
    if (event === 'beside') mocks.tell = handler;
    return () => {};
  },
  call: mocks.call,
}));

let page: Record<string, unknown> | undefined;
async function show(monitors: number, beside: Partial<Settings['games']['beside']> = {}, state: BesideState = { monitor: null, byHand: false }): Promise<void> {
  const settings = { ...defaultSettings(), language: 'de' as const };
  Object.assign(settings.games.beside, beside);
  Object.assign(settings.modules, { media: true, mixer: true, messages: true, games: true });
  app.settings = settings;
  app.env = { monitors: Array.from({ length: monitors }, (_, index) => ({ index, primary: !index })) } as unknown as Env;
  mocks.call.mockImplementation(async (cmd) => (cmd === 'beside_state' ? state : app.settings));
  page = mount(SecondScreen, { target: document.body });
  await Promise.resolve();
  await Promise.resolve();
  flushSync();
}
const text = () => document.body.textContent ?? '';
const button = (label: string) => [...document.querySelectorAll('button')].find((b) => b.textContent?.trim() === label);
const press = (label: string) => {
  button(label)!.click();
  flushSync();
};
const select = () => document.querySelector('select');
const tiles = () => app.settings.games.beside.tiles;

beforeEach(() => setLanguage('de'));
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
  mocks.call.mockReset();
});

it('says why nothing opens with one screen, and can be looked at anyway', async () => {
  await show(1);
  expect(text()).toContain('Gerade ist nur ein Bildschirm angeschlossen.');
  expect(select()).toBeNull();
  press('Ansehen');
  expect(mocks.call).toHaveBeenCalledWith('beside_show', { on: true });
  mocks.tell!({ monitor: 0, byHand: true });
  flushSync();
  press('Schließen');
  expect(mocks.call).toHaveBeenCalledWith('beside_show', { on: false });
});

it('asks for the screen only when there is a choice', async () => {
  await show(2);
  expect(text()).not.toContain('nur ein Bildschirm');
  expect(select()).toBeNull();
  await unmount(page!);
  await show(2, { monitor: 3 });
  expect([...select()!.options].map((o) => o.textContent)).toEqual(['Bildschirm 1 (Haupt)', 'Bildschirm 2', 'Bildschirm 4 (nicht angeschlossen)']);
  await unmount(page!);
  await show(3);
  expect(select()!.value).toBe('1');
});

it('keeps the order of the tiles and at least one of them', async () => {
  await show(2, { tiles: ['clock', 'playtime'] });
  press('Musik');
  expect(tiles()).toEqual(['clock', 'music', 'playtime']);
  press('Musik');
  press('Spielzeit');
  press('Uhr');
  expect(tiles()).toEqual(['clock']);
});

it('names tiles of modules that are off', async () => {
  await show(2);
  expect(text()).not.toContain('nicht zu sehen');
  app.settings.modules.mixer = false;
  app.settings.modules.messages = false;
  flushSync();
  expect(text()).toContain('nicht zu sehen: Mixer, Nachrichten.');
});

it('says that it waits while every screen is filled', async () => {
  await show(1, {}, { monitor: null, byHand: true });
  expect(text()).toContain('sobald einer frei ist');
  expect(button('Schließen')).toBeDefined();
});
