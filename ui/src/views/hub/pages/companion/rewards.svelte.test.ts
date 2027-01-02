import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { HEAD_WEAR, NECK_WEAR, TOYS, type Companion, type RewardsState } from '$lib/types';
import { defaultSettings } from '$lib/defaults';
import type { DeepPartial } from '$lib/ipc';
import { Rewards as Earned } from '$lib/companion/rewards.svelte';
import { news } from '$lib/companion/wear/names';
import { app, flushSettings, patch } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import Play from './Play.svelte';
import Rewards from './Rewards.svelte';

const UNLOCKS = [['beret', 5], ['tennis', 15], ['propeller', 30], ['pirate', 50], ['mouse', 75], ['medal', 105], ['graduate', 140]].map(([id, at]) => ({ id: id as string, at: at as number }));
const backend = vi.hoisted(() => ({ total: 0, broken: false, done: [] as unknown[], tell: undefined as ((state: unknown) => void) | undefined }));
const state = (total: number, fresh: string[] = []): RewardsState => ({ total, unlocks: UNLOCKS, gained: 0, fresh });
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async (cmd: string, args?: { patch?: unknown; act?: string }) => {
    if (cmd === 'rewards_state') {
      if (backend.broken) throw new Error('access denied');
      return state(backend.total);
    }
    backend.done.push([cmd, args?.patch ?? args?.act]);
    return app.settings;
  },
  on: (event: string, run: (state: unknown) => void) => {
    if (event === 'rewards') backend.tell = run;
    return () => {};
  },
}));

const closing: (() => unknown)[] = [];
const text = () => document.body.textContent.replaceAll('\u00ad', '').replace(/\s+/g, ' ').trim();
async function settle(): Promise<string> {
  await new Promise((done) => setTimeout(done));
  flushSync();
  return text();
}
function open(page: typeof Rewards | typeof Play): Promise<string> {
  closing.push($effect.root(() => {
    const earned = new Earned();
    const props = { earned, get pet() { return app.settings.appearance.companion; }, set: (companion: DeepPartial<Companion>) => patch({ appearance: { companion } }) };
    const opened = mount(page as typeof Rewards, { target: document.body, props });
    closing.push(() => unmount(opened));
  }));
  return settle();
}
const buttons = () => [...document.querySelectorAll('button')].map((b) => b.getAttribute('aria-label') ?? b.textContent.replaceAll('\u00ad', '').trim());
const press = (name: string) => [...document.querySelectorAll('button')][buttons().indexOf(name)]!.click();
const width = () => Number(document.querySelector('[role="progressbar"]')?.getAttribute('aria-valuenow'));

beforeEach(() => {
  setLanguage('de');
  app.settings = { ...defaultSettings(), language: 'de' };
  Object.assign(backend, { total: 0, broken: false, done: [] });
});
afterEach(async () => {
  for (const close of closing.splice(0)) await close();
  await flushSettings();
});

it('starts with an empty bar and everything to come', async () => {
  const shown = await open(Rewards);
  expect(shown).toContain('0 Leckerli gesammelt Noch 5 bis: Baskenmütze');
  expect(shown).toContain('Aufziehmaus ab 75');
  expect(width()).toBe(0);
  expect(document.querySelectorAll('.locked')).toHaveLength(7);
  expect(buttons()).toEqual(['Leckerli sammeln']);
});

it('puts on and takes off what is unlocked', async () => {
  backend.total = 40;
  expect(await open(Rewards)).toContain('40 Leckerli gesammelt Noch 10 bis: Piratenhut');
  expect(width()).toBe(50);
  expect(buttons()).toEqual(['Baskenmütze: Anziehen', 'Tennisball: Damit spielen', 'Propellermütze: Anziehen', 'Leckerli sammeln']);
  press('Baskenmütze: Anziehen');
  await settle();
  expect(app.settings.appearance.companion.wear.head).toBe('beret');
  press('Baskenmütze: Ausziehen');
  await settle();
  expect(app.settings.appearance.companion.wear.head).toBe('none');
});

it('throws the toy only after it is chosen', async () => {
  backend.total = 75;
  await open(Rewards);
  press('Aufziehmaus: Damit spielen');
  await settle();
  await settle();
  expect(app.settings.companion.toy).toBe('mouse');
  expect(backend.done).toEqual([['patch_settings', { companion: { toy: 'mouse' } }], ['companion_do', 'ball']]);
});

it('follows along, also to the end', async () => {
  await open(Rewards);
  backend.tell!(state(150, ['graduate']));
  flushSync();
  expect(text()).toContain('150 Leckerli gesammelt Alles ist freigeschaltet.');
  expect(document.querySelectorAll('.locked, [role="progressbar"]')).toHaveLength(0);
});

it('shows only the switch when nothing is counted', async () => {
  app.settings.companion.rewards = false;
  backend.total = 40;
  expect(await open(Rewards)).toBe('Belohnungen Leckerli sammeln Aus: Es wird nichts mehr gezählt. Was du schon hast, bleibt.');
  press('Leckerli sammeln');
  expect(await settle()).toContain('40 Leckerli gesammelt');
});

it('can load once more after a failure', async () => {
  backend.broken = true;
  expect(await open(Rewards)).toContain('Die Leckerli lassen sich nicht laden.');
  Object.assign(backend, { broken: false, total: 1 });
  press('Noch einmal');
  expect(await settle()).toContain('1 Leckerli gesammelt Noch 4 bis: Baskenmütze');
});

it('offers toys as soon as there is a choice', async () => {
  const toys = () => [...document.querySelectorAll('[aria-label="Spielzeug"] button')].map((b) => b.textContent.trim());
  backend.total = 14;
  expect(await open(Play)).toContain('Ball werfen');
  expect(toys()).toEqual([]);
  backend.tell!(state(15, ['tennis']));
  flushSync();
  expect(toys()).toEqual(['Wollknäuel', 'Tennisball']);
  press('Tennisball');
  await settle();
  expect(buttons()).toContain('Tennisball werfen');
  // From a backup, before it is unlocked here.
  app.settings.companion.toy = 'mouse';
  await settle();
  expect(toys()).toEqual(['Wollknäuel', 'Tennisball', 'Aufziehmaus']);
  expect(buttons()).toEqual(expect.arrayContaining(['Maus aufziehen', 'Maus wegräumen']));
});

it('has a name for everything that is new', () => {
  expect(UNLOCKS.every(({ id }) => [...HEAD_WEAR, ...NECK_WEAR, ...TOYS].some((known) => known === id))).toBe(true);
  expect(news('propeller', 'Noble')).toBe('Neu für Noble: Propellermütze.');
  setLanguage('en');
  expect(news('mouse', 'Noble')).toBe('New for Noble: Wind-up mouse.');
  expect(news('jetpack', 'Noble')).toBeUndefined();
});
