// Turns open windows and pinned apps into the entries of the dock.
import type { AppWindow, PinnedApp, StartApp } from '$lib/types';

export interface DockApp {
  /** Stable key for the list. */
  key: string;
  name: string;
  /** What starts another instance and gives the icon. */
  target: string;
  windows: AppWindow[];
  pinned: PinnedApp | null;
}

/** Programs whose file name differs from the name people know. */
const ALIASES: Record<string, string> = {
  msedge: 'edge', winword: 'word', powerpnt: 'powerpoint', windowsterminal: 'terminal', applicationframehost: '', olk: 'outlook', mspaint: 'paint', calculatorapp: 'rechner',
};
/** Words shared by many programs say nothing about which one it is. */
const GENERIC = new Set(['app', 'desktop', 'studio', 'microsoft', 'google', 'player', 'client', 'launcher', 'update', 'visual', 'windows', 'the']);

const fileName = (path: string): string => (path.split(/[\\/]/).pop() ?? path).replace(/\.(exe|lnk)$/i, '');
const squash = (text: string): string => text.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');

/** Identifies the program of a window. */
export const windowKey = (w: AppWindow): string => (w.exe || w.process).toLowerCase();

/** True when a start menu entry or pinned app belongs to the program of a window. */
export function belongs(app: { name: string; target: string }, w: AppWindow): boolean {
  if (app.target.toLowerCase() === w.exe.toLowerCase() && w.exe) return true;
  // Two different exe files are two programs, even when their names are alike.
  if (/\.exe$/i.test(app.target) && w.exe) return false;
  const process = squash(fileName(w.process || w.exe));
  const known = ALIASES[process] ?? process;
  if (!known) return false;
  const names = [app.name, fileName(app.target)];
  if (names.some((n) => squash(n) === known)) return true;
  return !GENERIC.has(known) && names.some((n) => n.toLowerCase().split(/[^\p{L}\p{N}]+/u).includes(known));
}

function displayName(w: AppWindow, apps: StartApp[]): string {
  const known = apps.find((a) => belongs(a, w));
  if (known) return known.name;
  const stem = fileName(w.process || w.exe);
  return stem.charAt(0).toUpperCase() + stem.slice(1);
}

/**
 * Pinned apps come first in their own order, then other running programs in the order they appeared.
 * `order` holds that order between calls and is updated in place.
 */
export function buildApps(windows: AppWindow[], pinned: PinnedApp[], apps: StartApp[], showRunning: boolean, order: string[]): DockApp[] {
  const running = new Map<string, AppWindow[]>();
  for (const w of windows) {
    const list = running.get(windowKey(w));
    if (list) list.push(w);
    else running.set(windowKey(w), [w]);
  }
  for (const key of running.keys()) if (!order.includes(key)) order.push(key);
  for (let i = order.length - 1; i >= 0; i--) if (!running.has(order[i]!)) order.splice(i, 1);

  const out: DockApp[] = pinned.map((pin) => {
    const own: AppWindow[] = [];
    for (const [key, list] of running) {
      if (!belongs(pin, list[0]!)) continue;
      own.push(...list);
      running.delete(key);
    }
    return { key: `pin:${pin.id}`, name: pin.name, target: pin.target, windows: own, pinned: pin };
  });
  if (!showRunning) return out;
  for (const key of order) {
    const list = running.get(key);
    if (list) out.push({ key, name: displayName(list[0]!, apps), target: list[0]!.exe, windows: list, pinned: null });
  }
  return out;
}

export type ClickAction = { do: 'launch' } | { do: 'activate' | 'minimize'; hwnd: number };

/** One window toggles. With several, every click brings the next one to the front. */
export function clickAction(app: DockApp, focused: number | null): ClickAction {
  const list = app.windows;
  if (!list.length) return { do: 'launch' };
  // Sorted by handle, because the order of windows changes with every activation.
  const stable = [...list].sort((a, b) => a.hwnd - b.hwnd);
  const at = stable.findIndex((w) => w.hwnd === focused);
  if (at < 0) return { do: 'activate', hwnd: (list.find((w) => !w.minimized) ?? list[0]!).hwnd };
  if (stable.length === 1) return { do: 'minimize', hwnd: stable[0]!.hwnd };
  return { do: 'activate', hwnd: stable[(at + 1) % stable.length]!.hwnd };
}

/** Moves one entry of a list. Returns a new list. */
export function move<T>(list: readonly T[], from: number, to: number): T[] {
  const out = [...list];
  const [item] = out.splice(from, 1);
  if (item !== undefined) out.splice(Math.min(out.length, Math.max(0, to)), 0, item);
  return out;
}

export function pinFrom(app: DockApp, apps: StartApp[]): PinnedApp {
  // The start menu entry survives updates that move the exe.
  const entry = app.windows[0] && apps.find((a) => belongs(a, app.windows[0]!));
  return entry ? { id: entry.id, name: entry.name, target: entry.target } : { id: app.key, name: app.name, target: app.target };
}
