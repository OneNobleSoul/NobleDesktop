import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { PAWS } from './place';
import Pet from './Pet.svelte';

vi.mock('$lib/ipc', async (original) => ({ ...(await original<typeof import('$lib/ipc')>()), call: async () => ({}), on: () => () => {} }));

let close: (() => void) | undefined;
afterEach(() => close?.());

it('stands on the ground also after the screen has changed', () => {
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => {}, removeEventListener: () => {} }));
  app.settings = defaultSettings();
  const props = $state({
    monitor: 0, paused: true, width: 1920, height: 1080, ground: 1030, attention: { seconds: 0, startled: false }, arrival: null,
    wear: app.settings.appearance.companion.wear, touchable: [],
  });
  const pet = mount(Pet, { target: document.body, props });
  close = () => void unmount(pet);
  const paws = () => Number(/, ([\d.]+)px/.exec(document.querySelector<HTMLElement>('.animal')!.style.transform)![1]) + 96 * PAWS;
  flushSync();
  const before = paws();
  props.ground = 700;
  flushSync();
  expect(before - paws()).toBeCloseTo(330);
});
