import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { BesideTile, Settings } from '$lib/types';
import Beside from './Beside.svelte';

const call = vi.hoisted(() => vi.fn<(cmd: string, args?: unknown) => Promise<unknown>>());
vi.mock('$lib/ipc', () => ({ isTauri: false, on: () => () => {}, call }));

const ANSWERS: Record<string, unknown> = {
  audio_state: { available: true, device: 'Kopfhörer', volume: 0.5, muted: false, sessions: [], mic: { available: false, device: '', volume: 0, muted: false } },
  media_state: { available: true, title: 'Nachtzug', artist: 'Demo', album: '', app: '', playing: false, positionMs: 0, durationMs: 1000, art: '' },
  messages_unread: [{ id: 'chat', name: 'Chat', count: 2 }],
  games_state: { running: null, profile: null, known: [], days: [] },
};
const SERVICE = { id: 'chat', name: 'Chat', url: 'https://example.com', enabled: true } as unknown as Settings['messages'][number];

let page: Record<string, unknown> | undefined;
async function show(tiles: BesideTile[], modules: Partial<Settings['modules']> = {}, messages = [SERVICE]): Promise<void> {
  const settings = { ...defaultSettings(), language: 'de' as const, messages };
  Object.assign(settings.modules, { media: true, mixer: true, messages: true, games: true }, modules);
  settings.games.beside.tiles = tiles;
  app.settings = settings;
  page = mount(Beside, { target: document.body });
  flushSync();
  await vi.waitFor(() => expect(document.querySelectorAll('.widget .content > *').length).toBe(document.querySelectorAll('.tile').length), 5000);
}
const text = () => document.body.textContent ?? '';
const asked = () => call.mock.calls.map(([cmd]) => cmd);

beforeEach(() => {
  call.mockImplementation(async (cmd) => ANSWERS[cmd]);
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  HTMLCanvasElement.prototype.getContext = (() => null) as never;
  setLanguage('de');
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
  call.mockReset();
  vi.unstubAllGlobals();
});

it('shows the chosen tiles of the modules that are on', async () => {
  await show(['clock', 'music', 'mixer', 'messages', 'playtime'], { mixer: false, games: false });
  expect(document.querySelectorAll('.tile')).toHaveLength(3);
  await vi.waitFor(() => expect(text()).toContain('Nachtzug'));
  expect(asked()).not.toContain('audio_state');
  expect(asked()).not.toContain('games_state');
});

it('falls back to the clock when nothing else is left', async () => {
  await show(['mixer'], { mixer: false });
  expect(document.querySelectorAll('.tile')).toHaveLength(1);
  expect(document.querySelector('time')).not.toBeNull();
});

it('only shows messages, because opening them would take the focus from the game', async () => {
  await show(['messages']);
  await vi.waitFor(() => expect(text()).toContain('2 ungelesen'));
  expect([...document.querySelectorAll('button')].map((b) => b.textContent?.trim())).toEqual(['Schließen']);
  expect(document.querySelector('input, textarea, select, [contenteditable]')).toBeNull();
});

it('offers no way to the settings without a service', async () => {
  await show(['messages'], {}, []);
  expect(text()).toContain('Kein Dienst eingerichtet.');
  expect(document.querySelectorAll('button')).toHaveLength(1);
});

it('closes itself and has no menu of the browser', async () => {
  await show(['clock']);
  document.querySelector<HTMLButtonElement>('.close')!.click();
  expect(call).toHaveBeenCalledWith('beside_show', { on: false });
  const menu = new MouseEvent('contextmenu', { bubbles: true, cancelable: true });
  document.querySelector('.tile')!.dispatchEvent(menu);
  expect(menu.defaultPrevented).toBe(true);
});
