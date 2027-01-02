import { beforeEach, expect, it } from 'vitest';
import { defaultSettings } from '../defaults';
import { setLanguage } from '../state/i18n.svelte';
import type { AppWindow, DockScreens } from '../types';
import { hasDock, monitorOptions, windowsFor, withMonitor } from './screens';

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
  expect(monitorOptions(two, 1, 2, 3).map((o) => o.value)).toEqual(['0', '1', '2', '3']);
  setLanguage('en');
  expect(monitorOptions([], 0)).toEqual([{ value: '0', label: 'Screen 1 (not connected)' }]);
});

it('always keeps one chosen screen', () => {
  expect(withMonitor([0], 2, true)).toEqual([0, 2]);
  expect(withMonitor([2], 0, true)).toEqual([0, 2]);
  expect(withMonitor([0, 2], 0, true)).toEqual([0, 2]);
  expect(withMonitor([0, 2], 0, false)).toEqual([2]);
  expect(withMonitor([2], 2, false)).toEqual([2]);
});

it('shares the windows between the docks and loses none', () => {
  const settings = defaultSettings();
  const windows = [0, 1, 2, 1].map((monitor, hwnd) => ({ hwnd, monitor }) as AppWindow);
  const shown = (index: number, monitors = 3) => windowsFor(windows, index, settings, monitors).map((w) => w.hwnd);
  settings.dock.screens = 'all';
  expect([0, 1, 2].map((i) => shown(i))).toEqual([[0, 1, 2, 3], [0, 1, 2, 3], [0, 1, 2, 3]]);
  settings.dock.ownWindows = true;
  expect([0, 1, 2].map((i) => shown(i))).toEqual([[0], [1, 3], [2]]);
  expect([shown(0, 1), shown(0, 2)], 'a window on a screen that is gone').toEqual([[0, 1, 2, 3], [0, 2]]);
  Object.assign(settings.dock, { screens: 'chosen', monitors: [1, 2] });
  expect([1, 2].map((i) => shown(i)), 'the main screen has none').toEqual([[0, 1, 3], [2]]);
  settings.dock.screens = 'main';
  expect(shown(0)).toEqual([0, 1, 2, 3]);
});
