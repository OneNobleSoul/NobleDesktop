export interface PanelProps {
  hide: () => void;
  /** The panel stays open when another window gets the focus. */
  pinned: boolean;
  setPinned: (on: boolean) => void;
}

/** Moves a selection through a list and stops at both ends. Null when the key is not for the list. */
export function step(e: KeyboardEvent, at: number, count: number): number | null {
  const target =
    e.key === 'ArrowDown' ? at + 1
    : e.key === 'ArrowUp' ? at - 1
    : e.key === 'PageDown' ? at + 6
    : e.key === 'PageUp' ? at - 6
    : e.ctrlKey && e.key === 'Home' ? 0
    : e.ctrlKey && e.key === 'End' ? count - 1
    : null;
  return target === null ? null : Math.max(0, Math.min(count - 1, target));
}

const GERMAN_KEYS: Record<string, string> = { Ctrl: 'Strg', Shift: 'Umschalt', Space: 'Leertaste', Delete: 'Entf' };

/** Writes `Ctrl+Alt+Space` the way it is printed on the keyboard. */
export const keyNames = (hotkey: string, locale: 'de' | 'en'): string =>
  hotkey.split('+').map((k) => (locale === 'de' && GERMAN_KEYS[k]) || k).join(' ');
