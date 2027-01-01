// Geometry and order of the simulated windows on the preview page.
import type { AppWindow, DockEdge, Platform, Rect } from '$lib/types';

/** Window id of the hub. It lives only on this page, the simulated backend does not know it. */
export const HUB = -1;

/** Strips at the edges that belong to the dock. */
export interface Insets { top: number; right: number; bottom: number; left: number }

export const insets = (edge: DockEdge, thickness: number): Insets => ({ top: 0, right: 0, bottom: 0, left: 0, [edge]: thickness });

export const workArea = (screen: { width: number; height: number }, i: Insets): Rect => ({
  x: i.left, y: i.top, w: Math.max(0, screen.width - i.left - i.right), h: Math.max(0, screen.height - i.top - i.bottom),
});

interface Place { at: [x: number, y: number]; size: [w: number, h: number]; min: [w: number, h: number] }

/** Places as a share of the free space, so they work on every screen. */
const PLACES: Record<string, Place> = {
  'chrome.exe': { at: [0.57, 0.16], size: [0.36, 0.48], min: [500, 330] },
  'code.exe': { at: [0.69, 0.72], size: [0.33, 0.42], min: [440, 300] },
  'spotify.exe': { at: [0.5, 0.46], size: [0, 0], min: [420, 180] },
};
const HUB_PLACE: Place = { at: [0.5, 0.4], size: [0.68, 0.8], min: [900, 600] };
const OTHER: Place = { at: [0.44, 0.4], size: [0.36, 0.46], min: [460, 320] };

export function firstPlace(id: number, process: string, area: Rect): Rect {
  const place = id === HUB ? HUB_PLACE : (PLACES[process] ?? OTHER);
  const size = (share: number, min: number, whole: number) => Math.round(Math.min(whole - 24, Math.max(min, share * whole)));
  const w = size(place.size[0], place.min[0], area.w);
  const h = size(place.size[1], place.min[1], area.h);
  return { x: Math.round(area.x + (area.w - w) * place.at[0]), y: Math.round(area.y + (area.h - h) * place.at[1]), w, h };
}

/** Keeps enough of the title bar on the screen to grab it again. */
export const reachable = (r: Rect, area: Rect): Rect => ({
  ...r,
  x: Math.min(area.x + area.w - 120, Math.max(area.x + 120 - r.w, r.x)),
  y: Math.min(area.y + area.h - 40, Math.max(area.y, r.y)),
});

/** Windows from back to front after the backend changed something. New and focused ones come to the front. */
export function restack(order: number[], windows: Pick<AppWindow, 'hwnd' | 'focused'>[]): number[] {
  const ids = windows.map((w) => w.hwnd);
  const known = order.filter((id) => id === HUB || ids.includes(id));
  const focused = windows.find((w) => w.focused)?.hwnd;
  const added = ids.filter((id) => !order.includes(id)).reverse();
  const next = [...known, ...added];
  return focused === undefined ? next : toFront(next, focused);
}

export const toFront = (order: number[], id: number): number[] => [...order.filter((x) => x !== id), id];

/** Upper edges the companion can walk on: of every window the widest part that no other window covers. */
export function platforms(frontFirst: readonly { id: number; rect: Rect }[]): Platform[] {
  const above: Rect[] = [];
  const out: Platform[] = [];
  for (const { id, rect } of frontFirst) {
    let free: [from: number, to: number][] = [[rect.x, rect.x + rect.w]];
    for (const r of above) {
      if (r.y > rect.y || r.y + r.h <= rect.y) continue;
      free = free.flatMap(([from, to]): [number, number][] => [[from, Math.min(to, r.x)], [Math.max(from, r.x + r.w), to]]).filter(([from, to]) => to > from);
    }
    const [from, to] = free.sort((p, q) => q[1] - q[0] - (p[1] - p[0]))[0] ?? [0, 0];
    if (to > from) out.push({ hwnd: id, x: from, y: rect.y, w: to - from, h: rect.h });
    above.push(rect);
  }
  return out;
}

/** True when the pressed keys are the shortcut written as `Ctrl+Alt+Space`. */
export function pressed(shortcut: string, e: Pick<KeyboardEvent, 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey' | 'code' | 'key'>): boolean {
  const parts = shortcut.toLowerCase().split('+').map((p) => p.trim());
  const key = parts.pop();
  if (!key) return false;
  const wants = (...names: string[]) => names.some((n) => parts.includes(n));
  if (wants('ctrl', 'control') !== e.ctrlKey || wants('alt') !== e.altKey || wants('shift') !== e.shiftKey || wants('win', 'super', 'meta') !== e.metaKey) return false;
  // The code is independent of the layout, where Alt turns letters into other characters.
  return e.code.toLowerCase().replace(/^(key|digit)/, '') === key || e.key.toLowerCase() === key;
}
