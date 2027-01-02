// Places of the tiles in the view for a second screen. All numbers are CSS pixels of the window.
import type { BesideTile, Rect } from '$lib/types';

export interface Spot extends Rect { tile: BesideTile }
interface Size { w: number; h: number }

/** At this size the widgets are drawn as on the desktop. */
const REFERENCE: Size = { w: 1280, h: 720 };
const MIN_ZOOM = 0.7;
const MAX_ZOOM = 2;
const GAP = 16;
const MARGIN = 28;
/** Room for the button to close it. */
const TOP = 46;
/** On a wider screen the sides stay free, or the eye would have to wander. */
const MAX_RATIO = 2.1;

type Column = [tile: BesideTile, weight: number][];
const LEFT: Column = [['clock', 40], ['playtime', 34], ['messages', 26]];
const RIGHT: Column = [['music', 42], ['mixer', 58]];
const UPRIGHT: Column = [['clock', 22], ['music', 17], ['mixer', 25], ['messages', 15], ['playtime', 21]];
/** Share of the left column. */
const LEFT_SHARE = 0.44;

const clamp = (n: number, min: number, max: number): number => Math.max(min, Math.min(max, n));

/** Puts the tiles below each other. Each gets its share of the height. */
function stack(column: Column, { x, y, w, h }: Rect, gap: number): Spot[] {
  const total = column.reduce((sum, [, weight]) => sum + weight, 0);
  const free = h - gap * (column.length - 1);
  let top = y;
  return column.map(([tile, weight]) => {
    const height = (free * weight) / total;
    const spot = { tile, x: Math.round(x), y: Math.round(top), w: Math.round(w), h: Math.round(height) };
    top += height + gap;
    return spot;
  });
}

/** `zoom` is how much larger the content of the widgets is drawn, `side` what stays free on the left and right. */
export function layout(tiles: readonly BesideTile[], area: Size): { zoom: number; side: number; spots: Spot[] } {
  const isUpright = area.h > area.w;
  const [long, short] = isUpright ? [area.h, area.w] : [area.w, area.h];
  const zoom = clamp(Math.min(long / REFERENCE.w, short / REFERENCE.h), MIN_ZOOM, MAX_ZOOM);
  const gap = GAP * zoom;
  const margin = MARGIN * zoom;
  const h = area.h - margin - TOP * zoom;
  const w = Math.min(area.w - 2 * margin, h * MAX_RATIO);
  const side = (area.w - w) / 2;
  const inside: Rect = { x: side, y: TOP * zoom, w, h };

  const shown = (column: Column): Column => column.filter(([tile]) => tiles.includes(tile));
  const [left, right] = [shown(LEFT), shown(RIGHT)];
  if (isUpright || !left.length || !right.length) return { zoom, side, spots: stack(isUpright ? shown(UPRIGHT) : [...left, ...right], inside, gap) };
  const first = (w - gap) * LEFT_SHARE;
  return { zoom, side, spots: [...stack(left, { ...inside, w: first }, gap), ...stack(right, { ...inside, x: inside.x + first + gap, w: w - gap - first }, gap)] };
}
