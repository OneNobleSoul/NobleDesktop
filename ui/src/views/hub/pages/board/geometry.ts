// Sizes and positions on the board. Items are never changed in place, so results can be kept per item.
import type { BoardItem } from '$lib/types';
import { radiusOf } from './stroke';
import { layoutOf } from './text';

export interface Point { x: number; y: number }
export interface Size { w: number; h: number }
export type Box = Point & Size;
export type ImageItem = Extract<BoardItem, { type: 'image' }>;
export type ShapeItem = Extract<BoardItem, { type: 'rect' | 'ellipse' | 'arrow' }>;
type StrokeItem = Extract<BoardItem, { type: 'stroke' }>;

export const isImage = (item: BoardItem): item is ImageItem => item.type === 'image';
export const isShape = (item: BoardItem): item is ShapeItem => item.type === 'rect' || item.type === 'ellipse' || item.type === 'arrow';
export const isText = (item: BoardItem) => item.type === 'text' || item.type === 'sticky';

const strokeBoxes = new WeakMap<StrokeItem, Box>();

function strokeBox(item: StrokeItem): Box {
  let box = strokeBoxes.get(item);
  if (!box) {
    let [left, top, right, bottom, pressure] = [Infinity, Infinity, -Infinity, -Infinity, 0];
    for (let i = 0; i < item.points.length; i += 3) {
      const [x, y, p] = [item.points[i]!, item.points[i + 1]!, item.points[i + 2]!];
      left = Math.min(left, x);
      right = Math.max(right, x);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
      pressure = Math.max(pressure, p);
    }
    const r = radiusOf(item.size, pressure);
    box = { x: item.x + left - r, y: item.y + top - r, w: right - left + 2 * r, h: bottom - top + 2 * r };
    strokeBoxes.set(item, box);
  }
  return box;
}

export function boxOf(item: BoardItem): Box {
  switch (item.type) {
    case 'stroke': return strokeBox(item);
    case 'text':
    case 'sticky': {
      const { width, height } = layoutOf(item);
      return { x: item.x, y: item.y, w: width, h: height };
    }
    case 'arrow': return { x: Math.min(item.x, item.x + item.w), y: Math.min(item.y, item.y + item.h), w: Math.abs(item.w), h: Math.abs(item.h) };
    default: return { x: item.x, y: item.y, w: item.w, h: item.h };
  }
}

export function around(boxes: Box[]): Box | undefined {
  if (!boxes.length) return undefined;
  const x = Math.min(...boxes.map((b) => b.x));
  const y = Math.min(...boxes.map((b) => b.y));
  return { x, y, w: Math.max(...boxes.map((b) => b.x + b.w)) - x, h: Math.max(...boxes.map((b) => b.y + b.h)) - y };
}

export const grow = (b: Box, by: number): Box => ({ x: b.x - by, y: b.y - by, w: b.w + 2 * by, h: b.h + 2 * by });
export const center = (b: Box): Point => ({ x: b.x + b.w / 2, y: b.y + b.h / 2 });
export const inside = (b: Box, p: Point): boolean => p.x >= b.x && p.y >= b.y && p.x <= b.x + b.w && p.y <= b.y + b.h;
export const overlap = (a: Box, b: Box): boolean => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
export const boxBetween = (a: Point, b: Point): Box => ({ x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(a.x - b.x), h: Math.abs(a.y - b.y) });

function distanceToLine(p: Point, a: Point, b: Point): number {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const length = dx * dx + dy * dy;
  const t = length ? Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / length)) : 0;
  return Math.hypot(p.x - a.x - t * dx, p.y - a.y - t * dy);
}

/** Whether a point is on an item. An empty shape is only touched at its line. `reach` helps to hit thin lines. */
export function hits(item: BoardItem, p: Point, reach: number): boolean {
  switch (item.type) {
    case 'rect':
    case 'ellipse': {
      const edge = item.size / 2 + reach;
      if (!inside(grow(item, edge), p)) return false;
      if (item.type === 'rect') return item.filled || !inside(grow(item, -edge), p);
      const [rx, ry] = [Math.max(item.w / 2, 0.1), Math.max(item.h / 2, 0.1)];
      const [dx, dy] = [p.x - item.x - rx, p.y - item.y - ry];
      const share = Math.hypot(dx / rx, dy / ry);
      if (item.filled && share <= 1) return true;
      return share > 0 && (Math.abs(share - 1) * Math.hypot(dx, dy)) / share <= edge;
    }
    case 'arrow': return distanceToLine(p, item, { x: item.x + item.w, y: item.y + item.h }) <= item.size / 2 + reach;
    case 'stroke': {
      if (!inside(grow(strokeBox(item), reach), p)) return false;
      const { points } = item;
      const at = (i: number): Point => ({ x: item.x + points[i]!, y: item.y + points[i + 1]! });
      for (let i = 0; i < points.length; i += 3) {
        if (distanceToLine(p, at(i), at(Math.min(i + 3, points.length - 3))) <= radiusOf(item.size, points[i + 2]!) + reach) return true;
      }
      return false;
    }
    default: return inside(boxOf(item), p);
  }
}

/** The topmost item at a point. */
export const itemAt = (items: BoardItem[], p: Point, reach: number): BoardItem | undefined => items.findLast((item) => hits(item, p, reach));

export const moved = <T extends BoardItem>(item: T, dx: number, dy: number): T => ({ ...item, x: item.x + dx, y: item.y + dy });

/** Carries an item along when the box around it changes. Text and pen strokes cannot be stretched, they use one factor. */
export function scaled(item: BoardItem, from: Box, to: Box): BoardItem {
  const sx = from.w ? to.w / from.w : 1;
  const sy = from.h ? to.h / from.h : 1;
  const s = Math.min(sx, sy);
  const place = { x: to.x + (item.x - from.x) * sx, y: to.y + (item.y - from.y) * sy };
  switch (item.type) {
    case 'stroke': return { ...item, ...place, size: item.size * s, points: item.points.map((n, i) => (i % 3 === 2 ? n : n * s)) };
    case 'text':
    case 'sticky': return { ...item, ...place, w: item.w * s, size: item.size * s };
    default: return { ...item, ...place, w: item.w * sx, h: item.h * sy };
  }
}

export type Handle = 'nw' | 'n' | 'ne' | 'e' | 'se' | 's' | 'sw' | 'w' | 'start' | 'end';
const CORNERS: Handle[] = ['nw', 'ne', 'se', 'sw'];

export function handlesFor(items: BoardItem[]): Handle[] {
  const [only] = items;
  if (!only) return [];
  if (items.length > 1) return CORNERS;
  if (only.type === 'arrow') return ['start', 'end'];
  if (only.type === 'rect' || only.type === 'ellipse') return [...CORNERS, 'n', 'e', 's', 'w'];
  return isText(only) ? [...CORNERS, 'e', 'w'] : CORNERS;
}

export function handleSpot(box: Box, handle: Handle, item: BoardItem | undefined): Point {
  if (item?.type === 'arrow') return handle === 'start' ? { x: item.x, y: item.y } : { x: item.x + item.w, y: item.y + item.h };
  const x = handle.includes('w') ? 0 : handle.includes('e') ? 1 : 0.5;
  const y = handle.startsWith('n') ? 0 : handle.startsWith('s') ? 1 : 0.5;
  return { x: box.x + box.w * x, y: box.y + box.h * y };
}

/** The box after pulling a handle by `dx` and `dy`. It never turns inside out. */
export function pulled(box: Box, handle: Handle, dx: number, dy: number, keepRatio: boolean, min: number): Box {
  const [west, north] = [handle.includes('w'), handle.startsWith('n')];
  const [across, down] = [west || handle.includes('e'), north || handle.startsWith('s')];
  let w = across ? Math.max(min, box.w + (west ? -dx : dx)) : box.w;
  let h = down ? Math.max(min, box.h + (north ? -dy : dy)) : box.h;
  if (keepRatio && box.w > 0 && box.h > 0) {
    // At a corner the way along the diagonal counts, so thin things do not jump.
    const along = (west ? -dx : dx) * box.w + (north ? -dy : dy) * box.h;
    const factor = across && down ? 1 + along / (box.w ** 2 + box.h ** 2) : across ? w / box.w : h / box.h;
    const s = Math.max(factor, min / Math.max(box.w, box.h));
    w = box.w * s;
    h = box.h * s;
  }
  return { x: west ? box.x + box.w - w : box.x, y: north ? box.y + box.h - h : box.y, w, h };
}

/** Snaps a direction to steps of 45 degrees. */
export function straight(dx: number, dy: number): Point {
  const step = Math.PI / 4;
  const angle = Math.round(Math.atan2(dy, dx) / step) * step;
  const length = Math.hypot(dx, dy);
  return { x: Math.cos(angle) * length, y: Math.sin(angle) * length };
}

export const GAP = 20;

/**
 * Columns of equal width without holes. Pictures keep their reading order, each one goes to the column that
 * is shortest so far. `ratio` is width by height of the area it should fill.
 */
export function masonry<T extends Size>(pictures: T[], at: Point, ratio: number, columnWidth?: number): (T & Box)[] {
  if (!pictures.length) return [];
  const widths = pictures.map((p) => p.w).sort((a, b) => a - b);
  const width = columnWidth ?? Math.min(480, Math.max(160, widths[Math.floor(widths.length / 2)]!));
  const heights = pictures.map((p) => (p.h / p.w) * width);
  const total = heights.reduce((sum, h) => sum + h + GAP, 0);
  // n columns are n * width wide and total / n high.
  const count = Math.min(pictures.length, Math.max(1, Math.round(Math.sqrt((ratio * total) / (width + GAP)))));
  const columns = Array<number>(count).fill(at.y);
  return pictures.map((picture, i) => {
    const column = columns.reduce((best, bottom, c) => (bottom < columns[best]! - 1 ? c : best), 0);
    const place = { x: at.x + column * (width + GAP), y: columns[column]!, w: width, h: heights[i]! };
    columns[column]! += heights[i]! + GAP;
    return { ...picture, ...place };
  });
}

/**
 * Arranges pictures of a board. What lies on a picture goes along with it. Everything else stays, so the
 * pictures move below it when they would cover something.
 */
export function tidied(items: BoardItem[], chosen: ReadonlySet<string>, ratio: number): BoardItem[] {
  const pictures = items.filter(isImage).filter((item) => chosen.has(item.id));
  const area = around(pictures);
  if (!area) return items;
  const row = pictures.reduce((sum, p) => sum + p.h, 0) / pictures.length;
  const line = (p: ImageItem) => Math.round(center(p).y / row);
  const inOrder = pictures.toSorted((a, b) => line(a) - line(b) || a.x - b.x || a.y - b.y);

  const carrier = new Map<string, ImageItem>();
  const free: Box[] = [];
  items.forEach((item, i) => {
    if (chosen.has(item.id) && isImage(item)) return;
    const box = boxOf(item);
    const below = isImage(item) ? undefined : items.slice(0, i).findLast((p): p is ImageItem => isImage(p) && chosen.has(p.id) && inside(p, center(box)));
    if (below) carrier.set(item.id, below);
    else free.push(box);
  });

  let result = masonry(inOrder, area, ratio);
  const place = grow(around(result)!, GAP);
  if (free.some((box) => overlap(place, box))) {
    const all = around(free)!;
    result = masonry(inOrder, { x: Math.min(area.x, all.x), y: all.y + all.h + 2 * GAP }, ratio);
  }
  const placed = new Map(result.map((item) => [item.id, item]));
  return items.map((item) => {
    const under = carrier.get(item.id);
    return under ? scaled(item, under, placed.get(under.id)!) : (placed.get(item.id) ?? item);
  });
}

/** A place for something new that covers nothing, as close to `near` as possible. */
export function freeSpot(taken: Box[], size: Size, near: Point): Point {
  const spot = (x: number, y: number): Box => ({ x: x - size.w / 2, y: y - size.h / 2, ...size });
  const free = (b: Box) => !taken.some((other) => overlap(grow(b, GAP / 2), other));
  const step = Math.max(24, Math.min(size.w, size.h) / 3);
  for (let ring = 0; ring < 24; ring++) {
    const turns = ring * 8 || 1;
    for (let i = 0; i < turns; i++) {
      const angle = (i / turns) * 2 * Math.PI;
      const candidate = spot(near.x + Math.cos(angle) * ring * step * 1.4, near.y + Math.sin(angle) * ring * step);
      if (free(candidate)) return candidate;
    }
  }
  // The neighbourhood is full: to the right of everything.
  const all = around(taken)!;
  return { x: all.x + all.w + GAP, y: near.y - size.h / 2 };
}

// Camera ----------------------------------------------------------------------

/** The point of the board in the middle of the window, and the scale. */
export interface View { x: number; y: number; zoom: number }
export const MIN_ZOOM = 0.05;
export const MAX_ZOOM = 8;

export const toBoard = (view: View, size: Size, p: Point): Point => ({ x: view.x + (p.x - size.w / 2) / view.zoom, y: view.y + (p.y - size.h / 2) / view.zoom });
export const toScreen = (view: View, size: Size, p: Point): Point => ({ x: (p.x - view.x) * view.zoom + size.w / 2, y: (p.y - view.y) * view.zoom + size.h / 2 });

/** Zooms so that the point under the pointer stays there. */
export function zoomAt(view: View, size: Size, at: Point, factor: number): View {
  const zoom = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, view.zoom * factor));
  const p = toBoard(view, size, at);
  return { zoom, x: p.x - (at.x - size.w / 2) / zoom, y: p.y - (at.y - size.h / 2) / zoom };
}

/** Shows a whole area. Small things are not blown up beyond their size. */
export function viewOf(area: Box, size: Size, margin = 72): View {
  const zoom = Math.min((size.w - 2 * margin) / Math.max(area.w, 1), (size.h - 2 * margin) / Math.max(area.h, 1), 1);
  return { ...center(area), zoom: Math.max(MIN_ZOOM, zoom) };
}
