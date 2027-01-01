import { beforeEach, expect, it } from 'vitest';
import type { GuestWidget } from '../types';
import { guests, isGuest } from './guests.svelte';
import { allWidgets, widgetDef, widgetDefs } from './registry';

const guest = (id: string, broken: string | null = null): GuestWidget => ({
  id, kind: `guest-${id}`, name: id, description: '', author: '', version: '1', size: { w: 200, h: 200 }, min: { w: 100, h: 100 }, max: { w: 400, h: 400 },
  surface: false, options: [{ key: 'minutes', type: 'number', label: 'Minutes', default: 5, min: 1, max: 60 }], slot: 0, revision: 1, linked: false, broken,
});

beforeEach(() => void (guests.widgets = [guest('sand'), guest('bad', 'index.html is missing')]));

it('adds the widgets from files to the built-in ones', () => {
  expect(allWidgets().map((d) => d.kind)).toEqual([...widgetDefs.map((d) => d.kind), 'guest-sand']);
  expect(widgetDef('guest-sand')?.config.map((f) => [f.key, f.default])).toEqual([['minutes', 5], ['surface', false]]);
});

it('knows no file that is damaged or not installed, but still whose it is', () => {
  expect(widgetDef('guest-bad')).toBeUndefined();
  expect(widgetDef('guest-other')).toBeUndefined();
  expect(isGuest('guest-other')).toBe(true);
  expect(isGuest('clock')).toBe(false);
});
