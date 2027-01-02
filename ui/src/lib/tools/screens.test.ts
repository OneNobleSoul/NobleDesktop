import { beforeEach, expect, it } from 'vitest';
import { defaultSettings } from '../defaults';
import { setLanguage } from '../state/i18n.svelte';
import type { DockScreens } from '../types';
import { hasDock, monitorOptions } from './screens';

beforeEach(() => setLanguage('de'));

const docks = (screens: DockScreens, chosen: number[], count: number, on = true): number[] => {
  const settings = defaultSettings();
  settings.modules.dock = on;
  Object.assign(settings.dock, { screens, monitors: chosen });
  // One more than there are, which never has a dock.
  return Array.from({ length: count + 1 }, (_, i) => i).filter((i) => hasDock(settings, i, count));
};

// The same table as in src-tauri/src/dock.rs.
it.each<[DockScreens, number[], one: number[], two: number[], three: number[]]>([
  ['main', [0], [0], [0], [0]],
  ['main', [1, 2], [0], [0], [0]],
  ['all', [0], [0], [0, 1], [0, 1, 2]],
  ['chosen', [1], [0], [1], [1]],
  ['chosen', [0, 2], [0], [0], [0, 2]],
  ['chosen', [7], [0], [0], [0]],
  ['chosen', [], [0], [0], [0]],
])('%s %j has docks on %j, %j and %j', (screens, chosen, ...expected) => {
  expect([1, 2, 3].map((count) => docks(screens, chosen, count))).toEqual(expected);
  expect(docks(screens, chosen, 3, false)).toEqual([]);
});

it('names every screen, and keeps one that is not connected', () => {
  const two = [{ index: 0, primary: true }, { index: 1, primary: false }];
  expect(monitorOptions(two, 1)).toEqual([{ value: '0', label: 'Bildschirm 1 (Haupt)' }, { value: '1', label: 'Bildschirm 2' }]);
  expect(monitorOptions(two, 2).at(-1)).toEqual({ value: '2', label: 'Bildschirm 3 (nicht angeschlossen)' });
  setLanguage('en');
  expect(monitorOptions([], 0)).toEqual([{ value: '0', label: 'Screen 1 (not connected)' }]);
});
