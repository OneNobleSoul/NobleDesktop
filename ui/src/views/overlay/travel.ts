// Ways from one monitor to another. Each overlay counts in CSS pixels from its own corner.
import type { MonitorInfo } from '$lib/types';

export type Screen = Pick<MonitorInfo, 'x' | 'y' | 'width' | 'height' | 'scale'>;
export interface Point { x: number; y: number }
type Side = 'left' | 'right';

/** The side where the animal leaves one monitor and the side where it enters the other. */
export function route(from: Screen, to: Screen): { leave: Side; enter: Side } {
  const shared = Math.min(from.x + from.width, to.x + to.width) - Math.max(from.x, to.x);
  const right = to.x + to.width / 2 > from.x + from.width / 2;
  // One above the other: around the corner and back in on the same side.
  if (shared > Math.min(from.width, to.width) / 2) return right ? { leave: 'right', enter: 'right' } : { leave: 'left', enter: 'left' };
  return right ? { leave: 'right', enter: 'left' } : { leave: 'left', enter: 'right' };
}

/** A point of one monitor as seen from another one. */
export function seenFrom(to: Screen, from: Screen, p: Point): Point {
  return { x: (from.x + p.x * from.scale - to.x) / to.scale, y: (from.y + p.y * from.scale - to.y) / to.scale };
}

/** The other monitor that lies under a part of this area, and under most of it when there are several. */
export function across(screens: readonly Screen[], own: number, area: { x: number; y: number; w: number; h: number }): number | null {
  const from = screens[own];
  if (!from) return null;
  let best = 0;
  let found: number | null = null;
  const left = from.x + area.x * from.scale;
  const top = from.y + area.y * from.scale;
  for (const [i, s] of screens.entries()) {
    if (i === own) continue;
    const w = Math.min(left + area.w * from.scale, s.x + s.width) - Math.max(left, s.x);
    const h = Math.min(top + area.h * from.scale, s.y + s.height) - Math.max(top, s.y);
    if (w <= 0 || h <= 0 || w * h <= best) continue;
    best = w * h;
    found = i;
  }
  return found;
}

/** The monitor under a point, null in the gaps between them. */
export function screenAt(screens: readonly Screen[], own: number, p: Point): number | null {
  const from = screens[own];
  if (!from) return null;
  const x = from.x + p.x * from.scale;
  const y = from.y + p.y * from.scale;
  const found = screens.findIndex((s) => x >= s.x && x < s.x + s.width && y >= s.y && y < s.y + s.height);
  return found < 0 ? null : found;
}
