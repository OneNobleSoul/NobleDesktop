// Magnetic edges while moving and resizing. Lines of other widgets win over the 8 px grid.
import type { Rect } from '$lib/types';
import { GRID, MARGIN, type Limits } from './layout';

export interface Guide { axis: 'x' | 'y'; at: number; from: number; to: number }
export interface Snapped { rect: Rect; guides: Guide[] }

/** Distance at which a line starts to pull. */
const REACH = 7;
/** Space kept between neighbours and to the edge of the screen. */
export const GAP = 16;
export const EDGE = 24;

interface Line { at: number; /** Set when the line belongs to a widget, for the length of the guide. */ of?: Rect; /** Position of the drawn line, when it differs. */ mark?: number }

/** One dimension at a time: `x` with width, or `y` with height. */
interface Axis { start: 'x' | 'y'; size: 'w' | 'h'; cross: 'x' | 'y'; crossSize: 'w' | 'h' }
const AXES: Axis[] = [
  { start: 'x', size: 'w', cross: 'y', crossSize: 'h' },
  { start: 'y', size: 'h', cross: 'x', crossSize: 'w' },
];

const toGrid = (n: number, origin: number): number => origin + Math.round((n - origin) / GRID) * GRID;

function nearest(value: number, lines: Line[]): { line: Line; delta: number } | null {
  let best: { line: Line; delta: number } | null = null;
  for (const line of lines) {
    const delta = line.at - value;
    if (Math.abs(delta) <= REACH && (!best || Math.abs(delta) < Math.abs(best.delta))) best = { line, delta };
  }
  return best;
}

/** Widgets side by side keep a gap, but only when they really are neighbours in the other direction. */
const beside = (a: Rect, b: Rect, axis: Axis): boolean =>
  a[axis.cross] < b[axis.cross] + b[axis.crossSize] + GAP && b[axis.cross] < a[axis.cross] + a[axis.crossSize] + GAP;

function guide(axis: Axis, line: Line, rect: Rect, area: Rect): Guide {
  const other = line.of ?? area;
  return {
    axis: axis.start, at: line.mark ?? line.at,
    from: Math.min(rect[axis.cross], other[axis.cross]),
    to: Math.max(rect[axis.cross] + rect[axis.crossSize], other[axis.cross] + other[axis.crossSize]),
  };
}

export function snapMove(moving: Rect, others: Rect[], area: Rect): Snapped {
  const rect = { ...moving };
  const guides: Guide[] = [];
  const found: { axis: Axis; line: Line }[] = [];
  for (const axis of AXES) {
    const { start, size } = axis;
    const near = others.filter((o) => beside(moving, o, axis));
    const from = area[start];
    const to = from + area[size];
    const first: Line[] = [
      { at: from + EDGE, mark: from + EDGE },
      ...others.map((o) => ({ at: o[start], of: o })),
      ...near.map((o) => ({ at: o[start] + o[size] + GAP, of: o, mark: o[start] + o[size] })),
    ];
    const last: Line[] = [
      { at: to - EDGE, mark: to - EDGE },
      ...others.map((o) => ({ at: o[start] + o[size], of: o })),
      ...near.map((o) => ({ at: o[start] - GAP, of: o, mark: o[start] })),
    ];
    const middle: Line[] = [{ at: from + area[size] / 2 }, ...others.map((o) => ({ at: o[start] + o[size] / 2, of: o }))];
    const hits = [nearest(rect[start], first), nearest(rect[start] + rect[size], last), nearest(rect[start] + rect[size] / 2, middle)].filter((h) => h !== null);
    const best = hits.sort((a, b) => Math.abs(a.delta) - Math.abs(b.delta))[0];
    if (best) {
      rect[start] = Math.round(rect[start] + best.delta);
      found.push({ axis, line: best.line });
    } else {
      rect[start] = toGrid(rect[start], from);
    }
  }
  // Guides are built last, so they reach the final position in both directions.
  for (const { axis, line } of found) guides.push(guide(axis, line, rect, area));
  return { rect, guides };
}

/** Moves the bottom right corner. Equal sizes and lines of other widgets pull. */
export function snapResize(sizing: Rect, others: Rect[], area: Rect, limits: Limits): Snapped {
  const rect = { ...sizing };
  const found: { axis: Axis; line: Line }[] = [];
  for (const axis of AXES) {
    const { start, size } = axis;
    const lines: Line[] = [
      { at: area[start] + area[size] - EDGE },
      ...others.flatMap((o) => [
        { at: o[start] + o[size], of: o },
        ...(beside(sizing, o, axis) ? [{ at: o[start] - GAP, of: o, mark: o[start] }] : []),
        { at: rect[start] + o[size], of: o, mark: rect[start] + o[size] },
      ]),
    ];
    const hit = nearest(rect[start] + rect[size], lines);
    const wanted = hit ? rect[size] + hit.delta : Math.round(rect[size] / GRID) * GRID;
    const room = area[start] + area[size] - MARGIN - rect[start];
    const allowed = Math.max(limits.min[size], Math.min(limits.max[size], room, wanted));
    if (hit && allowed === wanted) found.push({ axis, line: hit.line });
    rect[size] = Math.round(allowed);
  }
  return { rect, guides: found.map(({ axis, line }) => guide(axis, line, rect, area)) };
}
