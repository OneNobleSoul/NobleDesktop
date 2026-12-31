import type { Locale } from '$lib/state/i18n.svelte';
import type { HotkeyAction } from '$lib/types';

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

export type HotkeyProblem = 'modifier' | 'windows' | { usedBy: HotkeyAction };

const reserved = new Set([
  'Ctrl+Alt+Delete', 'Ctrl+C', 'Ctrl+V', 'Ctrl+X', 'Ctrl+Z', 'Ctrl+Y', 'Ctrl+A', 'Ctrl+S', 'Ctrl+F', 'Ctrl+P', 'Ctrl+N', 'Ctrl+O', 'Ctrl+W', 'Ctrl+T',
  'Alt+F4', 'Alt+Space', 'Ctrl+Shift+T', 'Ctrl+Shift+N',
]);

/** Why a combination should not be used, or null when it is fine. */
export function hotkeyProblem(keys: string, action: HotkeyAction, all: Record<HotkeyAction, string>): HotkeyProblem | null {
  const parts = keys.split('+');
  const alone = /^F\d+$/.test(keys);
  if (!alone && !parts.some((p) => p === 'Ctrl' || p === 'Alt' || p === 'Super')) return 'modifier';
  if (reserved.has(keys) || parts.includes('Super')) return 'windows';
  const other = (Object.keys(all) as HotkeyAction[]).find((id) => id !== action && all[id] === keys);
  return other ? { usedBy: other } : null;
}
