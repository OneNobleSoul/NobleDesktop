import { local, translator } from '$lib/state/i18n.svelte';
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

const cannot = translator({
  old: ['Der Diskret-Modus braucht Windows 10 ab Version 2004.', 'Discreet mode needs Windows 10 version 2004 or later.'],
  remote: ['Über Remotedesktop geht es nicht. Windows würde die Fenster auch vor dir verbergen.', 'This does not work over Remote Desktop. Windows would hide the windows from you as well.'],
});
/** Since this build a program can leave its windows out. */
const FIRST_BUILD = 19041;

/** Why discreet mode is not possible. */
export const whyUnsupported = (osBuild: number): string => cannot(osBuild >= FIRST_BUILD ? 'remote' : 'old');
