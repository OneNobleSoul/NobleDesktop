import { translator, type Locale } from '$lib/state/i18n.svelte';
import type { HotkeyAction, Workspace } from '$lib/types';

const MODIFIERS = ['Ctrl', 'Alt', 'Shift', 'Super'] as const;

const german: Record<string, string> = { Ctrl: 'Strg', Shift: 'Umschalt', Super: 'Win', Space: 'Leertaste', Delete: 'Entf', Insert: 'Einfg', Home: 'Pos1', End: 'Ende', PageUp: 'Bild auf', PageDown: 'Bild ab' };
const english: Record<string, string> = { Super: 'Win', PageUp: 'Page up', PageDown: 'Page down' };
const arrows: Record<string, string> = { ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→' };

/** `Ctrl+Alt+Space` as the words printed on the keyboard. */
export function hotkeyParts(keys: string, locale: Locale): string[] {
  const names = { ...arrows, ...(locale === 'de' ? german : english) };
  return keys ? keys.split('+').map((k) => names[k] ?? k) : [];
}

/** Name of a key as the backend expects it. Uses the position, so it works with every layout. */
function keyName(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit\d$/.test(code)) return code.slice(5);
  if (/^(F([1-9]|1\d|2[0-4])|Space|Arrow(Up|Down|Left|Right)|Home|End|PageUp|PageDown|Insert|Delete)$/.test(code)) return code;
  return null;
}

type KeyInput = Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>;

/** Accelerator for a key press, or null while only modifiers are held or the key cannot be used. */
export function hotkeyFrom(e: KeyInput): string | null {
  const key = keyName(e.code);
  if (!key) return null;
  const held = [e.ctrlKey, e.altKey, e.shiftKey, e.metaKey];
  return [...MODIFIERS.filter((_, i) => held[i]), key].join('+');
}

/** `usedBy` is the name of an action or a workspace. */
export type HotkeyProblem = 'modifier' | 'windows' | { usedBy: string };

const reserved = new Set([
  'Ctrl+Alt+Delete', 'Ctrl+C', 'Ctrl+V', 'Ctrl+X', 'Ctrl+Z', 'Ctrl+Y', 'Ctrl+A', 'Ctrl+S', 'Ctrl+F', 'Ctrl+P', 'Ctrl+N', 'Ctrl+O', 'Ctrl+W', 'Ctrl+T',
  'Alt+F4', 'Alt+Space', 'Ctrl+Shift+T', 'Ctrl+Shift+N',
]);

/** Why a combination should not be used, or null when it is fine. `is_accelerator` in noble-core is its twin. */
export function hotkeyProblem(keys: string, usedBy: (keys: string) => string | null): HotkeyProblem | null {
  const parts = keys.split('+');
  const alone = /^F\d+$/.test(keys);
  if (!alone && !parts.some((p) => p === 'Ctrl' || p === 'Alt' || p === 'Super')) return 'modifier';
  if (reserved.has(keys) || parts.includes('Super')) return 'windows';
  const name = usedBy(keys);
  return name === null ? null : { usedBy: name };
}

export const actionName = translator({
  palette: ['Schnellsuche', 'Quick search'], clipboard: ['Zwischenablage', 'Clipboard'], shelf: ['Dateiablage', 'File shelf'], mixer: ['Lautstärkemixer', 'Volume mixer'],
  focus: ['Fokus', 'Focus'], nextLook: ['Nächster Look', 'Next look'], hideAll: ['Alles ausblenden', 'Hide everything'], quick: ['Schnelleinstellungen', 'Quick settings'],
  board: ['Pinnwand', 'Board'], discreet: ['Diskret', 'Discreet mode'], screenText: ['Text vom Bildschirm', 'Text from the screen'], screenshot: ['Bildschirmfoto', 'Screenshot'],
} satisfies Record<HotkeyAction, readonly [string, string]>);

/** A file may hold the same keys in another order. */
const sorted = (keys: string): string => keys.toLowerCase().split('+').sort().join('+');

/** Name of the action or workspace that has a combination already. `own` is the one that asks, by action or id. */
export function hotkeyOwner(keys: string, own: string, hotkeys: Record<HotkeyAction, string>, workspaces: Workspace[]): string | null {
  const has = (other: string) => other !== '' && sorted(other) === sorted(keys);
  const action = (Object.keys(hotkeys) as HotkeyAction[]).find((id) => id !== own && has(hotkeys[id]));
  return action ? actionName(action) : (workspaces.find((w) => w.id !== own && has(w.hotkey))?.name ?? null);
}
