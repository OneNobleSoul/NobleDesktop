import { app, patch } from '../state/app.svelte';
import type { WidgetInstance } from '../types';

/** Plain copies: patches are cloned, and reactive proxies cannot be. */
export const currentWidgets = (): WidgetInstance[] => $state.snapshot(app.settings.appearance.widgets);

export const saveWidgets = (widgets: WidgetInstance[]): void => patch({ appearance: { widgets } });

export function saveWidgetConfig(id: string, config: Record<string, unknown>): void {
  saveWidgets(currentWidgets().map((w) => (w.id === id ? { ...w, config: { ...w.config, ...config } } : w)));
}
