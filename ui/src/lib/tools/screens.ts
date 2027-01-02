// Which screens there are to choose from, and which of them have a dock.
import { translator } from '../state/i18n.svelte';
import type { MonitorInfo, Settings } from '../types';

const t = translator({ monitor: ['Bildschirm', 'Screen'], main: ['Haupt', 'main'], gone: ['nicht angeschlossen', 'not connected'] });

/** Choices for a select. `chosen` stays in the list while that screen is not connected. */
export const monitorOptions = (monitors: readonly Pick<MonitorInfo, 'index' | 'primary'>[], chosen: number): { value: string; label: string }[] => [
  ...monitors.map((m) => ({ value: String(m.index), label: `${t('monitor')} ${m.index + 1}${m.primary ? ` (${t('main')})` : ''}` })),
  ...(monitors.some((m) => m.index === chosen) ? [] : [{ value: String(chosen), label: `${t('monitor')} ${chosen + 1} (${t('gone')})` }]),
];

/** The same rule as `is_on` in src-tauri/src/dock.rs. `monitors` is how many are connected. */
export function hasDock({ modules, dock }: Pick<Settings, 'modules' | 'dock'>, index: number, monitors: number): boolean {
  if (!modules.dock || index >= monitors) return false;
  if (dock.screens === 'all') return true;
  if (dock.screens === 'main' || !dock.monitors.some((i) => i < monitors)) return index === 0;
  return dock.monitors.includes(index);
}
