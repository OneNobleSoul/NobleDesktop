import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import CompanionPage from './CompanionPage.svelte';

const backend = vi.hoisted(() => ({ running: null as unknown, treats: 0 }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async (cmd: string) => {
    if (cmd === 'games_state') return { running: backend.running, known: [], days: [] };
    return cmd === 'rewards_state' ? { total: backend.treats, unlocks: [{ id: 'beret', at: 5 }, { id: 'medal', at: 105 }], gained: 0, fresh: [] } : app.settings;
  },
  on: () => () => {},
}));

let page: ReturnType<typeof mount> | undefined;
async function settle(): Promise<string> {
  await new Promise((done) => setTimeout(done));
  flushSync();
  return document.body.textContent.replaceAll('\u00ad', '').replace(/\s+/g, ' ');
}
function open(date: Date): Promise<string> {
  vi.setSystemTime(date);
  page = mount(CompanionPage, { target: document.body });
  return settle();
}
const stop = () => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'Abschalten');

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => {}, removeEventListener: () => {} }));
  for (const name of ['ResizeObserver', 'IntersectionObserver']) vi.stubGlobal(name, class { observe() {} unobserve() {} disconnect() {} });
  // The clock stands still in a hidden window.
  vi.spyOn(document, 'hidden', 'get').mockReturnValue(false);
  setLanguage('de');
  app.settings = { ...defaultSettings(), language: 'de' };
  Object.assign(backend, { running: null, treats: 0 });
  app.env = { monitors: [{ index: 0, x: 0, y: 0, width: 1920, height: 1080, scale: 1, primary: true, name: '' }] } as unknown as typeof app.env;
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  vi.useRealTimers();
});

it('tells where a hat comes from that nobody has chosen, and takes it off', async () => {
  expect(await open(new Date(2027, 0, 1, 12))).toContain('Von selbst aufgesetzt: Partyhut, wegen der Feiertage.');
  stop()!.click();
  expect(await settle()).not.toContain('Von selbst aufgesetzt');
  expect([app.settings.companion.seasonal, app.settings.games.headset]).toEqual([false, true]);
});

it('tells the same about the headset', async () => {
  backend.running = { id: 'valorant', name: 'VALORANT', since: 0 };
  expect(await open(new Date(2027, 5, 1, 12))).toContain('Von selbst aufgesetzt: Headset, weil ein Spiel läuft.');
  stop()!.click();
  expect(await settle()).not.toContain('Von selbst aufgesetzt');
  expect([app.settings.companion.seasonal, app.settings.games.headset]).toEqual([true, false]);
});

it('offers new things only once they are unlocked, or worn already', async () => {
  const offered = () => [...document.querySelectorAll('[role="group"] button')].map((b) => b.textContent.replaceAll('\u00ad', '').trim()).filter((name) => ['Krone', 'Baskenmütze', 'Piratenhut', 'Medaille'].includes(name));
  const day = new Date(2027, 5, 1, 12);
  await open(day);
  expect(offered()).toEqual(['Krone']);
  await unmount(page!);
  backend.treats = 5;
  await open(day);
  expect(offered()).toEqual(['Krone', 'Baskenmütze']);
  app.settings.appearance.companion.wear.neck = 'medal';
  await settle();
  expect(offered()).toEqual(['Krone', 'Baskenmütze', 'Medaille']);
});

it('is silent about a hat of your own and on ordinary days', async () => {
  expect(await open(new Date(2027, 5, 1, 12))).not.toContain('Von selbst aufgesetzt');
  await unmount(page!);
  app.settings.appearance.companion.wear.head = 'crown';
  expect(await open(new Date(2027, 0, 1, 12))).not.toContain('Von selbst aufgesetzt');
});
