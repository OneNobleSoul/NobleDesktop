// Where the menu of the animal opens.
import type { Rect } from '$lib/types';

export interface MenuSpot { x: number; y: number; side: 'above' | 'left' | 'right' }

const GAP = 8;
/** Beside the animal there are also tail and whiskers, which are not part of its body. */
const SIDE_GAP = 16;
/** Distance from the edge of the screen. */
export const EDGE = 10;
const clamp = (n: number, min: number, max: number): number => Math.max(min, Math.min(Math.max(min, max), n));

/** Above the animal if there is room, otherwise on the side with more room. Always completely on the screen, on whole pixels for sharp text. */
export function menuSpot(at: Rect, w: number, h: number, width: number, height: number): MenuSpot {
  const above = at.y - GAP - h;
  const keepX = (x: number): number => Math.round(clamp(x, EDGE, width - w - EDGE));
  const keepY = (y: number): number => Math.round(clamp(y, EDGE, height - h - EDGE));
  if (above >= EDGE) return { x: keepX(at.x + at.w / 2 - w / 2), y: keepY(above), side: 'above' };
  const right = width - at.x - at.w > at.x;
  return { x: keepX(right ? at.x + at.w + SIDE_GAP : at.x - SIDE_GAP - w), y: keepY(at.y), side: right ? 'right' : 'left' };
}
