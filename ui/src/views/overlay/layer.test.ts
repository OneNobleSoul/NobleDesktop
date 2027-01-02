import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Rect } from '$lib/types';
import CompanionLayer from './CompanionLayer.svelte';

const backend = vi.hoisted(() => ({ listeners: new Map<string, Set<(value: unknown) => void>>(), regions: [] as unknown[][], front: [] as boolean[], place: 0 }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async (name: string, args?: { regions: unknown[]; on: boolean }) => {
    if (name === 'set_hit_regions') backend.regions.push(args!.regions);
    if (name === 'companion_front') backend.front.push(args!.on);
    if (name === 'companion_place') return { monitor: backend.place, arrival: null };
    return name === 'messages_unread' ? [] : {};
  },
  on: (event: string, run: (value: unknown) => void) => {
    const all = backend.listeners.get(event) ?? new Set();
    backend.listeners.set(event, all.add(run));
    return () => all.delete(run);
  },
}));

let close: (() => void) | undefined;
beforeEach(() => {
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => {}, removeEventListener: () => {} }));
  for (const name of ['ResizeObserver', 'IntersectionObserver']) vi.stubGlobal(name, class { observe() {} unobserve() {} disconnect() {} });
  setLanguage('de');
  app.settings = defaultSettings();
  app.env = { monitors: [{ index: 0, x: 0, y: 0, width: 1920, height: 1080, workX: 0, workY: 0, workWidth: 1920, workHeight: 1030, scale: 1, primary: true, name: '' }] } as unknown as typeof app.env;
  Object.assign(backend, { regions: [], front: [], place: 0 });
  backend.listeners.clear();
});
afterEach(() => close?.());

async function open(window: 'den' | 'overlay', companion: Partial<typeof app.settings.companion>): Promise<void> {
  Object.assign(app.settings.companion, companion);
  const layer = mount(CompanionLayer, { target: document.body, props: { monitor: 0, behind: window === 'den' } });
  close = () => void unmount(layer);
  await new Promise((r) => setTimeout(r));
  flushSync();
}
function tell(event: string, value: unknown): void {
  for (const run of backend.listeners.get(event) ?? []) run(value);
  flushSync();
}
const animal = () => document.querySelector('.animal') !== null;
const bubble = () => document.querySelector('.bubble')?.textContent.trim() ?? null;
const say = (text: string) => tell('say', { text, ms: 9000 });

it('has the animal and its words in the overlay', async () => {
  await open('overlay', { behind: false });
  say('Hallo');
  expect([animal(), bubble()]).toEqual([true, 'Hallo']);
});

it('only speaks in the overlay while the animal lives behind the windows', async () => {
  await open('overlay', { behind: true });
  say('Hallo');
  expect([animal(), bubble()]).toEqual([false, 'Hallo']);
});

it('has the animal without its words in the den', async () => {
  await open('den', { behind: true });
  say('Hallo');
  tell('reminder:due', { id: 'a', text: 'Tee' });
  expect([animal(), bubble()]).toEqual([true, null]);
  // The app waits for the first report before it lets the animal walk.
  expect(backend.regions.length).toBeGreaterThan(0);
  const last = backend.regions.at(-1) as Rect[];
  expect(last.length).toBeGreaterThan(0);
});

it('comes to the front for its menu', async () => {
  const rightClick = () => {
    document.querySelector('button.touch')!.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
    flushSync();
  };
  await open('den', { behind: true });
  rightClick();
  expect(backend.front).toEqual([true]);
  tell('companion:rests', true);
  expect(backend.front).toEqual([true, false]);
  close!();
  document.body.replaceChildren();

  await open('overlay', { behind: false });
  rightClick();
  expect(backend.front).toEqual([true, false]);
});

it('shows the animal in the hand on a monitor without a den', async () => {
  backend.place = 1;
  await open('overlay', { behind: true });
  expect(animal()).toBe(false);
  tell('companion:carry', { x: 40, y: 500 });
  expect(document.querySelector('svg')).not.toBeNull();
  // It is at home here now, in a den of its own.
  tell('companion:here', { monitor: 0, arrival: null });
  expect(document.querySelector('svg')).toBeNull();
});

it('moves with the setting while both windows are open', async () => {
  await open('den', { behind: true });
  app.settings.companion.behind = false;
  flushSync();
  expect(animal()).toBe(false);
});

it('rests when the app says so, and not with the other visuals', async () => {
  await open('overlay', { awake: true });
  const disabled = () => document.querySelector<HTMLButtonElement>('button.touch')!.disabled;
  tell('visuals:paused', true);
  expect(disabled()).toBe(false);
  tell('companion:rests', true);
  expect(disabled()).toBe(true);
});
