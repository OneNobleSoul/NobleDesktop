// Places of windows in words and as rectangles, and what is remembered again.
import type { MonitorInfo, WorkspaceDraftEntry, WorkspaceEntry, WorkspaceWindow } from '$lib/types';

export const MAX_ENTRIES = 30;
export type MonitorRef = WorkspaceWindow['monitor'];

/** The connected monitors the way a workspace remembers them. */
export const monitorRefs = (monitors: MonitorInfo[]): MonitorRef[] =>
  monitors.map(({ name, index, primary }, at) => ({ name, nth: monitors.slice(0, at).filter((other) => other.name === name).length, index, primary }));

export const isConnected = (wanted: MonitorRef, present: MonitorRef[]): boolean => present.some((m) => m.name === wanted.name && m.nth === wanted.nth);

/** Place in the list of the monitor a window will open on, -1 without any. `find_monitor` in noble-core is its twin. */
export function monitorAt(wanted: MonitorRef, present: MonitorRef[]): number {
  const primary = present.findIndex((m) => m.primary);
  const candidates = [
    wanted.name ? present.findIndex((m) => m.name === wanted.name && m.nth === wanted.nth) : -1,
    wanted.primary ? primary : -1,
    present.findIndex((m) => m.index === wanted.index),
    primary,
    present.length ? 0 : -1,
  ];
  return candidates.find((at) => at >= 0) ?? -1;
}

const PARTS = {
  left: [0, 0, 0.5, 1], right: [0.5, 0, 0.5, 1], top: [0, 0, 1, 0.5], bottom: [0, 0.5, 1, 0.5],
  topLeft: [0, 0, 0.5, 0.5], topRight: [0.5, 0, 0.5, 0.5], bottomLeft: [0, 0.5, 0.5, 0.5], bottomRight: [0.5, 0.5, 0.5, 0.5],
} as const;
type Part = keyof typeof PARTS;
/** `open` has no place, `own` is any other one. */
export type Place = 'open' | 'maximized' | 'minimized' | 'own' | Part;
export const PLACES = ['maximized', 'left', 'right', 'top', 'bottom', 'topLeft', 'topRight', 'bottomLeft', 'bottomRight', 'minimized', 'open'] as const satisfies Place[];

/** Borders and rounding make a snapped window a little larger or smaller. */
const isNear = (a: number, b: number) => Math.abs(a - b) < 0.012;

export function placeOf(window: WorkspaceWindow | null): Place {
  if (!window) return 'open';
  if (window.state !== 'normal') return window.state;
  const now = [window.x, window.y, window.w, window.h];
  return (Object.keys(PARTS) as Part[]).find((id) => PARTS[id].every((value, at) => isNear(value, now[at]!))) ?? 'own';
}

/** Where a window without a state of its own goes: the middle, with some room around it. */
const MIDDLE = { x: 0.15, y: 0.1, w: 0.7, h: 0.8 };

export function windowAt(place: Exclude<Place, 'own'>, before: WorkspaceWindow | null, monitor: MonitorRef): WorkspaceWindow | null {
  if (place === 'open') return null;
  const old = before ?? { ...MIDDLE, monitor };
  // The size behind a maximized or minimized window is where it goes back to.
  if (place === 'maximized' || place === 'minimized') return { ...old, state: place };
  const [x, y, w, h] = PARTS[place];
  return { monitor: old.monitor, x, y, w, h, state: 'normal' };
}

export interface Choice {
  entry: WorkspaceEntry;
  title: string;
  chosen: boolean;
  /** `closed` and `opens` are entries from before: one has no window now, the other one never gets a place. */
  note: '' | 'minimized' | 'closed' | 'opens';
}

const same = (a: string, b: string) => a !== '' && a.toLowerCase() === b.toLowerCase();

/** Name of the last file or folder in the parameters, which most programs show in the title. */
const subject = (args: string): string => args.split(/[\\/"=\s]+/).filter(Boolean).pop()?.replace(/\.\w+$/, '').toLowerCase() ?? '';

/**
 * The open windows as entries. One that belongs to an entry from before keeps its name, parameters and id, and
 * what has no window now stays as it was.
 */
export function choices(open: WorkspaceDraftEntry[], before: WorkspaceEntry[]): Choice[] {
  const left = [...before];
  const known = (window: WorkspaceDraftEntry): WorkspaceEntry | undefined => {
    const fits = left.filter((e) => e.kind === window.kind && (same(e.target, window.target) || same(e.identity, window.target) || same(`shell:AppsFolder\\${e.identity}`, window.target)));
    const shown = fits.find((e) => subject(e.args).length > 2 && window.title.toLowerCase().includes(subject(e.args)));
    const entry = shown ?? fits.find((e) => !e.args) ?? fits[0];
    if (entry) left.splice(left.indexOf(entry), 1);
    return entry;
  };
  const now = open.map((window): Choice => {
    const { title, minimized, ...fresh } = window;
    const old = known(window);
    // Ids of two different captures are alike.
    const entry = old ? { ...old, window: old.window && fresh.window } : { ...fresh, id: crypto.randomUUID() };
    return { entry, title, chosen: !!old || !minimized, note: entry.window ? (minimized ? 'minimized' : '') : 'opens' };
  });
  return [...now, ...left.map((entry): Choice => ({ entry, title: '', chosen: true, note: entry.window ? 'closed' : 'opens' }))];
}

/** Shows characters that are invisible, look like a space or turn the order around, so a path cannot pretend to be another one. */
export const visible = (text: string): string =>
  text.replace(/[\p{C}\p{Zl}\p{Zp}\p{DI}\u2800]|(?! )\p{Zs}/gu, (c) => `[U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}]`);

/** A web address the way the backend wants it, or null. */
export function webAddress(text: string): string | null {
  const typed = text.trim();
  const url = URL.parse(/^https?:\/\//i.test(typed) ? typed : `https://${typed}`);
  return typed && !/\s/.test(typed) && url && !url.username && (url.hostname.includes('.') || url.hostname === 'localhost') ? url.href : null;
}
