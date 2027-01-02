// Which screens there are to choose from, and which of them have a dock.
import { translator } from '../state/i18n.svelte';
import type { AppWindow, MonitorInfo, Settings } from '../types';

const t = translator({ monitor: ['Bildschirm', 'Screen'], main: ['Haupt', 'main'], gone: ['nicht angeschlossen', 'not connected'] });

/** Choices for a select. Those in `chosen` stay in the list while that screen is not connected. */
export const monitorOptions = (monitors: readonly Pick<MonitorInfo, 'index' | 'primary'>[], ...chosen: readonly number[]): { value: string; label: string }[] => [
  ...monitors.map((m) => ({ value: String(m.index), label: `${t('monitor')} ${m.index + 1}${m.primary ? ` (${t('main')})` : ''}` })),
  ...chosen.filter((i) => !monitors.some((m) => m.index === i)).map((i) => ({ value: String(i), label: `${t('monitor')} ${i + 1} (${t('gone')})` })),
];

/** The same rule as `is_on` in src-tauri/src/dock.rs. `monitors` is how many are connected. */
export function hasDock({ modules, dock }: Pick<Settings, 'modules' | 'dock'>, index: number, monitors: number): boolean {
  if (!modules.dock || index >= monitors) return false;
  if (dock.screens === 'all') return true;
  if (dock.screens === 'main' || !dock.monitors.some((i) => i < monitors)) return index === 0;
  return dock.monitors.includes(index);
}

/** The chosen monitors with one more or one less. The last one stays. */
export function withMonitor(list: readonly number[], index: number, on: boolean): number[] {
  const rest = list.filter((i) => i !== index);
  return on || !rest.length ? [...rest, index].sort((a, b) => a - b) : rest;
}

/** What the dock of one monitor lists. Windows on a screen without a dock are in the first dock, so all of them can be reached. */
export function windowsFor(windows: AppWindow[], index: number, settings: Pick<Settings, 'modules' | 'dock'>, monitors: number): AppWindow[] {
  if (!settings.dock.ownWindows) return windows;
  const docks = Array.from({ length: monitors }, (_, i) => i).filter((i) => hasDock(settings, i, monitors));
  return windows.filter((w) => (docks.includes(w.monitor) ? w.monitor : docks[0]) === index);
}
