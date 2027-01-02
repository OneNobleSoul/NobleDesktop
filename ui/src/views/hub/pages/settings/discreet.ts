import { local } from '$lib/state/i18n.svelte';
import type { LocalText } from '$lib/types';

/** Windows of ours by the start of their label. */
const NAMES: Record<string, LocalText> = {
  hub: { de: 'dieses Fenster', en: 'this window' },
  dock: 'Dock',
  island: { de: 'Insel', en: 'Island' },
  flyout: { de: 'Schnellzugriff', en: 'Quick panels' },
  desk: 'Widgets',
  den: { de: 'Begleiter', en: 'Companion' },
  overlay: { de: 'Begleiter und Effekte', en: 'Companion and effects' },
  beside: { de: 'Zweiter Bildschirm', en: 'Second screen' },
  shot: { de: 'Bildschirmfoto', en: 'Screenshot' },
  recorder: { de: 'Bildschirmaufnahme', en: 'Screen recording' },
  message: { de: 'Nachrichten', en: 'Messages' },
  web: { de: 'Webseiten', en: 'Websites' },
};

/** Names of windows that Windows did not leave out, each one once. */
export function windowNames(labels: string[]): string {
  const names = labels.map((label) => NAMES[label.split('-')[0]!]).filter((name) => name !== undefined);
  return [...new Set(names.map(local))].join(', ');
}
