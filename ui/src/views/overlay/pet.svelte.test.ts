import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { CompanionAct } from '$lib/types';
import { PAWS } from './place';
import Pets from './Pets.svelte';

const events = vi.hoisted(() => new Map<string, (value: unknown) => void>());
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async () => ({}),
  on: (event: string, run: (value: unknown) => void) => {
    events.set(event, run);
    return () => {};
  },
}));

let close: (() => void) | undefined;
beforeEach(() => {
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => {}, removeEventListener: () => {} }));
  for (const name of ['ResizeObserver', 'IntersectionObserver']) vi.stubGlobal(name, class { observe() {} unobserve() {} disconnect() {} });
  setLanguage('de');
  app.settings = defaultSettings();
  app.env = { monitors: [{ index: 0, x: 0, y: 0, width: 1920, height: 1080, scale: 1, primary: true, name: '' }] } as unknown as typeof app.env;
});
afterEach(() => close?.());

function open(paused: boolean) {
  const props = $state({
    monitor: 0, paused, width: 1920, height: 1080, ground: 1030, attention: { seconds: 0, startled: false }, touchable: [],
    animals: [{ who: 'first' as const, look: app.settings.appearance.companion, wear: app.settings.appearance.companion.wear, arrival: null, behind: false, follows: true }],
  });
  const pet = mount(Pets, { target: document.body, props });
  close = () => void unmount(pet);
  flushSync();
  return props;
}
const ball = () => document.querySelector<HTMLElement>('div.touch');
function act(what: CompanionAct): void {
  events.get('companion:do')!(what);
  flushSync();
}
function menu(on: Element): string[] {
  on.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
  flushSync();
  return [...document.querySelectorAll('[role="menu"] button')].map((b) => b.textContent.trim());
}

it('stands on the ground also after the screen has changed', () => {
  const props = open(true);
  const paws = () => Number(/, ([\d.]+)px/.exec(document.querySelector<HTMLElement>('.animal')!.style.transform)![1]) + 96 * PAWS;
  const before = paws();
  props.ground = 700;
  flushSync();
  expect(before - paws()).toBeCloseTo(330);
});

it('offers to put the ball away while there is one', () => {
  open(false);
  const animal = document.querySelector('button.touch')!;
  expect(menu(animal)).not.toContain('Ball wegräumen');
  act('ball');
  expect(ball()).not.toBeNull();
  // A right-click on the ball does it as well.
  expect(menu(ball()!)).toContain('Ball wegräumen');
  [...document.querySelectorAll<HTMLButtonElement>('[role="menu"] button')].find((b) => b.textContent.trim() === 'Ball wegräumen')!.click();
  flushSync();
  expect([ball(), document.querySelector('[role="menu"]')]).toEqual([null, null]);
  act('putAway');
  expect(ball()).toBeNull();
});

it('leaves no ball behind when it rests', () => {
  const props = open(false);
  act('ball');
  props.paused = true;
  flushSync();
  expect(ball()).toBeNull();
});
