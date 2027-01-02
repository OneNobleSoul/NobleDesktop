import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Env, GamesState } from '$lib/types';
import { isoDay } from '$lib/widgets/data/calendar';
import { hub } from '../../state/hub.svelte';
import Play from './Play.svelte';

const game = (id: string, minutes: number) => ({ id, name: id, seconds: minutes * 60 });
const backend = vi.hoisted(() => ({ state: {} as unknown, calls: [] as string[] }));
vi.mock('$lib/ipc', () => ({
  call: async (cmd: string) => {
    backend.calls.push(cmd);
    return cmd === 'games_state' ? structuredClone(backend.state) : cmd === 'games_programs' ? ['chrome.exe', 'kart.exe'] : cmd === 'games_forget' ? undefined : app.settings;
  },
  on: () => () => {},
}));

let page: ReturnType<typeof mount> | undefined;
async function settle(): Promise<string> {
  await new Promise((done) => setTimeout(done));
  flushSync();
  return document.body.textContent.replaceAll('\u00a0', ' ');
}
function open(state: Partial<GamesState>): Promise<string> {
  backend.state = { running: null, known: [{ id: 'valorant', name: 'VALORANT' }], days: [], ...state };
  page = mount(Play, { target: document.body });
  return settle();
}
const today = (...games: ReturnType<typeof game>[]) => [{ date: isoDay(new Date()), games }];
const button = (name: string) => [...document.querySelectorAll('button')].find((b) => (b.ariaLabel ?? b.textContent).trim() === name)!;

beforeEach(() => {
  setLanguage('de');
  app.settings = { ...defaultSettings(), language: 'de' };
  app.env = { monitors: [] } as unknown as Env;
  backend.calls.length = 0;
  HTMLDialogElement.prototype.showModal = HTMLDialogElement.prototype.close = vi.fn();
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
});

it('names the game that runs and for how long', async () => {
  const running = { id: 'valorant', name: 'VALORANT', since: Date.now() - 84 * 60_000 - 5000 };
  const text = await open({ running });
  expect(text).toContain('Läuft seit 1 h 24 min');
  expect(text).toContain('Noch keine Spielzeit');
  app.settings.modules.games = false;
  expect(await settle()).toContain('Spiele werden nicht erkannt');
});

it('puts the fourth game and all after it together, and shows a day on its own', async () => {
  const text = await open({ days: today(game('a', 50), game('b', 40), game('c', 30), game('d', 20), game('e', 10)) });
  expect(text).toContain('Andere30 min');
  expect(text).toContain('Letzte 14 Tage2 h 30 min');
  const bars = [...document.querySelectorAll<HTMLButtonElement>('[role="toolbar"] button')];
  expect(bars).toHaveLength(14);
  expect(bars.at(-1)!.ariaLabel?.replaceAll('\u00a0', ' ')).toContain('2 h 30 min, a 50 min, b 40 min, c 30 min, d 20 min, e 10 min');
  bars[0]!.click();
  expect(await settle()).toContain('nicht gespielt');
  expect(bars.map((b) => b.tabIndex)).toEqual([0, ...Array(13).fill(-1)]);
});

it('asks before the playtime is deleted', async () => {
  await open({ days: today(game('a', 50)) });
  button('Spielzeit löschen').click();
  expect(await settle()).toContain('Das lässt sich nicht zurücknehmen.');
  expect(backend.calls).not.toContain('games_forget');
  button('Löschen').click();
  await settle();
  expect(backend.calls).toContain('games_forget');
});

it('takes open programs as games and offers them no longer', async () => {
  await open({});
  button('kart.exe als Spiel eintragen').click();
  await settle();
  expect(app.settings.games.extra).toEqual(['kart.exe']);
  expect(button('kart.exe als Spiel eintragen')).toBeUndefined();
  button('VALORANT').click();
  await settle();
  expect(app.settings.games.skip).toEqual(['valorant']);
});

it('mentions the headset only while there is a companion, and leads to turbo', async () => {
  expect(await open({})).toContain('Headset');
  app.settings.modules.companion = false;
  const text = await settle();
  expect(text).not.toContain('Headset');
  expect(text).toContain('der ist gerade ausgeschaltet');
  button('Zu Turbo').click();
  expect([hub.page, hub.tabs.cleanup, hub.section]).toEqual(['cleanup', 'turbo', 'turbo']);
});
