import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Brain } from '$lib/companion/brain';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Rect } from '$lib/types';
import CompanionLayer from './CompanionLayer.svelte';

const backend = vi.hoisted(() => ({ listeners: new Map<string, Set<(value: unknown) => void>>(), regions: [] as unknown[][], front: [] as boolean[], nap: [] as boolean[], place: 0, sent: [] as unknown[] }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async (name: string, args?: { regions: unknown[]; on: boolean; patch: unknown }) => {
    if (name === 'set_hit_regions') backend.regions.push(args!.regions);
    if (name === 'companion_front') backend.front.push(args!.on);
    if (name === 'companion_nap') backend.nap.push(args!.on);
    if (name === 'open_hub' || name === 'companion_go') backend.sent.push(args);
    if (name === 'companion_place') return { monitor: backend.place, arrival: null };
    if (name === 'get_env') return app.env;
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
  Object.assign(backend, { regions: [], front: [], nap: [], place: 0, sent: [] });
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

describe('with a second animal', () => {
  const second = (change: Partial<typeof app.settings.companion.second> = {}) => ({ second: { ...app.settings.companion.second, enabled: true, ...change } });
  const touch = () => [...document.querySelectorAll<HTMLElement>('button.touch')];
  const names = () => touch().map((b) => b.getAttribute('aria-label'));
  const menuOf = (who: number): string[] => {
    touch()[who]!.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
    flushSync();
    return entries().map((b) => b.textContent.trim());
  };
  const entries = () => [...document.querySelectorAll<HTMLButtonElement>('[role="menu"] button')];
  const press = (label: string) => {
    entries().find((b) => b.textContent.trim() === label)!.click();
    flushSync();
  };
  const other = { index: 1, x: 1920, y: 0, width: 1920, height: 1080, workX: 1920, workY: 0, workWidth: 1920, workHeight: 1080, scale: 1, primary: false, name: 'B' };
  const addMonitor = () => (app.env = { ...app.env, monitors: [app.env.monitors[0]!, other] } as unknown as typeof app.env);

  it('both can be touched, and one of them speaks', async () => {
    await open('overlay', second());
    say('Hallo');
    expect(names()).toEqual(['Noble streicheln', 'Mia streicheln']);
    expect(document.querySelectorAll('.bubble')).toHaveLength(1);
    // Two animals and the bubble, which has no size in here.
    expect(backend.regions.at(-1)).toHaveLength(2);
    // Only one of them decides whether the app may send them to another monitor.
    expect(backend.nap).toEqual([false]);
  });

  it('one that is alone on a monitor does not speak, and nobody is asked about its nap', async () => {
    addMonitor();
    backend.place = 1;
    await open('overlay', second({ apart: true, monitor: 0 }));
    expect(names()).toEqual(['Mia streicheln']);
    say('Hallo');
    expect(bubble()).toBeNull();
    // Warnings are for every monitor.
    tell('reminder:due', { id: 'a', text: 'Tee' });
    expect(bubble()).toContain('Tee');
    menuOf(0);
    press('Schlafen legen');
    expect(backend.nap).toEqual([]);
  });

  it('comes and goes with the setting, also right after the first one was put down', async () => {
    await open('overlay', second());
    tell('companion:here', { monitor: 0, arrival: { side: 'hand', x: 400, y: 300 } });
    app.settings.companion.second.enabled = false;
    flushSync();
    expect(names()).toEqual(['Noble streicheln']);
    app.settings.companion.second.enabled = true;
    flushSync();
    expect(names()).toHaveLength(2);
  });

  it('each has a menu of its own', async () => {
    addMonitor();
    await open('overlay', second());
    expect(menuOf(0)).toContain('Beide auf Bildschirm 2 (B) schicken');
    press('Einstellungen');
    expect(menuOf(1)).toContain('Beide auf Bildschirm 2 (B) schicken');
    press('Einstellungen');
    expect(backend.sent).toEqual([{ page: 'companion', tab: 'first' }, { page: 'companion', tab: 'second' }]);
    app.settings.companion.second.apart = true;
    app.settings.companion.second.monitor = 0;
    flushSync();
    expect(menuOf(1)).toContain('Auf Bildschirm 2 (B) schicken');
    press('Auf Bildschirm 2 (B) schicken');
    // The first one still lives here.
    expect(app.settings.companion.monitor).toBe(0);
  });

  it('opens the menu of the other one instead of closing that of the first', async () => {
    await open('overlay', second());
    const title = () => document.querySelector('[role="menu"]')?.getAttribute('aria-label');
    menuOf(0);
    expect(title()).toBe('Noble');
    menuOf(1);
    expect([title(), document.querySelectorAll('[role="menu"]').length]).toEqual(['Mia', 1]);
    menuOf(1);
    expect(title()).toBeUndefined();
  });

  it('the treat is for the one that was clicked, and for both from outside', async () => {
    await open('overlay', second());
    menuOf(1);
    press('Leckerli geben');
    expect(document.querySelectorAll('.treat')).toHaveLength(1);
    tell('companion:do', 'treat');
    expect(document.querySelectorAll('.treat')).toHaveLength(3);
  });

  it('nobody feels like travelling while one is in bed, or when the first one does not roam', async () => {
    const abroad = vi.spyOn(Brain.prototype, 'abroad', 'set');
    const last = () => abroad.mock.calls.slice(-2).map(([on]) => on);
    addMonitor();
    await open('overlay', { ...second(), everywhere: true });
    expect(last()).toEqual([true, true]);
    menuOf(0);
    press('Schlafen legen');
    expect(last()).toEqual([false, false]);
    menuOf(0);
    press('Aufwecken');
    expect(last()).toEqual([true, true]);
    app.settings.appearance.companion.behavior = 'followMouse';
    flushSync();
    expect(last()).toEqual([false, false]);
    abroad.mockRestore();
  });

  it('a guest goes home alone, unless it is called back', async () => {
    const x = () => Number(/translate\(([-\d.]+)px/.exec(document.querySelectorAll<HTMLElement>('.animal')[1]!.style.transform)![1]);
    addMonitor();
    await open('overlay', { ...second({ apart: true, monitor: 1 }), everywhere: true });
    tell('companion:here', { monitor: 0, arrival: null, guest: true });
    expect(names()).toHaveLength(2);
    const edge = x();
    await vi.waitFor(() => expect(x()).toBeLessThan(edge - 10), 3000);
    tell('companion:call', { to: 1, who: 'second' });
    tell('companion:call', { to: 0, who: 'second' });
    await new Promise((r) => setTimeout(r, 600));
    expect(backend.sent).toEqual([]);
    tell('companion:call', { to: 1, who: 'second' });
    await vi.waitFor(() => expect(backend.sent).toEqual([{ to: 1, arrival: { side: 'left', who: 'second' } }]), 3000);
  });

  it('the one in the hand is shown where it is carried to', async () => {
    addMonitor();
    backend.place = 1;
    await open('overlay', second());
    tell('companion:carry', { x: 40, y: 500, who: 'second' });
    expect(document.querySelectorAll('svg')).toHaveLength(1);
    tell('companion:here', { monitor: 0, arrival: { side: 'hand', x: 40, y: 500, who: 'second' } });
    expect(document.querySelectorAll('.animal')).toHaveLength(2);
    expect(document.querySelectorAll('svg')).toHaveLength(document.querySelectorAll('.animal svg').length);
  });
});

it('gets one treat for something done, and tells about new things', async () => {
  const treats = () => document.querySelectorAll('.treat').length;
  const rewards = (fresh: string[] = [], gained = 1) => tell('rewards', { total: 5, unlocks: [], gained, fresh });
  await open('overlay', {});
  rewards();
  expect([treats(), bubble()]).toEqual([1, null]);
  rewards([], 0);
  expect(treats()).toBe(1);
  tell('focus', { phase: 'work' });
  rewards(['beret', 'from-a-newer-version']);
  expect([treats(), bubble()]).toEqual([1, 'Neu für Noble: Baskenmütze.']);
});
