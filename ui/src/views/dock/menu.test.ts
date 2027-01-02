import { beforeEach, expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Env, MonitorInfo } from '$lib/types';
import { dockMenu } from './menu';

const entry = (count: number) => {
  app.env = { monitors: Array.from({ length: count }, (_, index) => ({ index }) as MonitorInfo) } as Env;
  return dockMenu(() => {}).find((e) => e.kind === 'action' && e.label === 'Auf allen Bildschirmen');
};

beforeEach(() => {
  setLanguage('de');
  app.settings = defaultSettings();
});

it('offers the other screens only when there are some', () => {
  expect(entry(1)).toBeUndefined();
  expect(entry(2)).toMatchObject({ checked: false });
  app.settings.dock.screens = 'chosen';
  expect(entry(2)).toMatchObject({ checked: false });
  app.settings.dock.screens = 'all';
  expect(entry(2)).toMatchObject({ checked: true });
});
