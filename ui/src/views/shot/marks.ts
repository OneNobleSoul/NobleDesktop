// What lies on a screenshot, in pixels of the picture, and the geometry for drawing it.

export interface Point { x: number; y: number }
export interface Size { width: number; height: number }
/** Whole pixels inside of the picture. */
export interface Area { x: number; y: number; w: number; h: number }

export type Mark =
  | { kind: 'arrow' | 'line'; from: Point; to: Point; color: string; width: number }
  | { kind: 'box'; area: Area; color: string; width: number }
  | { kind: 'text'; at: Point; text: string; color: string; size: number }
  /** `dark`: the ground below is, so it has to get brighter there. */
  | { kind: 'highlight'; area: Area; color: string; dark: boolean }
  | { kind: 'black'; area: Area }
  | { kind: 'mosaic'; area: Area; tile: number; colors: readonly [string, string]; seed: number };
export type Kind = Mark['kind'];
export type Tool = 'crop' | Kind;

/** Never changed, always replaced. So `doc === finished` tells whether something is new. */
export interface Doc { readonly crop: Area; readonly marks: readonly Mark[] }

export const COLORS = { red: '#e5273d', yellow: '#ffcf1a', green: '#18a558', blue: '#1f6feb', white: '#ffffff', black: '#000000' } as const;
export type ColorName = keyof typeof COLORS;
export type Thickness = 's' | 'm' | 'l';
/** For a scale of 100 %. */
export const WIDTHS: Record<Thickness, number> = { s: 2, m: 4, l: 7 };
export const TEXT_SIZES: Record<Thickness, number> = { s: 16, m: 24, l: 36 };

export const whole = ({ width, height }: Size): Area => ({ x: 0, y: 0, w: width, h: height });
export const isSame = (a: Area, b: Area): boolean => a.x === b.x && a.y === b.y && a.w === b.w && a.h === b.h;
export const isInside = (a: Area, { x, y }: Point): boolean => x >= a.x && y >= a.y && x <= a.x + a.w && y <= a.y + a.h;

const clamp = (value: number, from: number, to: number): number => Math.min(Math.max(value, from), to);

/** The place closest to `at` from where something of this size stays inside. What is too large begins at the edge. */
export function into({ x, y, w, h }: Area, at: Point, { width, height }: Size = { width: 0, height: 0 }): Point {
  return { x: Math.max(x, Math.min(at.x, Math.floor(x + w - width))), y: Math.max(y, Math.min(at.y, Math.floor(y + h - height))) };
}

/**
 * All pixels the box between two places touches, cut at the edges of the picture. What the user has covered
 * only in part is covered whole, so no row or column of a word shows at the border.
 */
export function touched(a: Point, b: Point, { width, height }: Size): Area {
  const side = (p: number, q: number, end: number): [from: number, length: number] => {
    const from = clamp(Math.floor(Math.min(p, q)), 0, end - 1);
    return [from, clamp(Math.ceil(Math.max(p, q)), from + 1, end) - from];
  };
  const [x, w] = side(a.x, b.x, width);
  const [y, h] = side(a.y, b.y, height);
  return { x, y, w, h };
}

/** The end of a line from `a` towards `b` in steps of 45 degrees. */
export function straight(a: Point, b: Point): Point {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const step = (Math.round(Math.atan2(dy, dx) / (Math.PI / 4)) * Math.PI) / 4;
  const [cos, sin] = [Math.cos(step), Math.sin(step)];
  const length = dx * cos + dy * sin;
  return { x: a.x + length * cos, y: a.y + length * sin };
}

/** The corner opposite of `a` that makes a square and still follows `b`. */
export function squared(a: Point, b: Point): Point {
  const side = Math.max(Math.abs(b.x - a.x), Math.abs(b.y - a.y));
  return { x: a.x + (b.x < a.x ? -side : side), y: a.y + (b.y < a.y ? -side : side) };
}

/** Tip, both wings, and where the shaft ends so that it does not look out of the tip. */
export function arrowHead(from: Point, to: Point, width: number): { left: Point; right: Point; neck: Point } {
  const length = Math.hypot(to.x - from.x, to.y - from.y);
  const head = Math.min(width * 3 + 8, length * 0.7);
  const angle = Math.atan2(to.y - from.y, to.x - from.x);
  const back = (turn: number, by: number): Point => ({ x: to.x - Math.cos(angle + turn) * by, y: to.y - Math.sin(angle + turn) * by });
  return { left: back(0.46, head), right: back(-0.46, head), neck: back(0, head * 0.7) };
}

// Crop ---------------------------------------------------------------------------

/** Which sides of the frame a handle moves. */
export const HANDLES = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'] as const;
export type Handle = (typeof HANDLES)[number];

/** The frame after one of its handles was pulled to `to`. Beyond the opposite side it turns over. */
export function pulled(frame: Area, handle: Handle, to: Point, size: Size): Area {
  const [right, bottom] = [frame.x + frame.w, frame.y + frame.h];
  const at = { x: Math.round(to.x), y: Math.round(to.y) };
  const [x1, x2] = handle.includes('w') ? [at.x, right] : handle.includes('e') ? [frame.x, at.x] : [frame.x, right];
  const [y1, y2] = handle.includes('n') ? [at.y, bottom] : handle.includes('s') ? [frame.y, at.y] : [frame.y, bottom];
  return touched({ x: x1, y: y1 }, { x: x2, y: y2 }, size);
}

/** The whole frame moved, without leaving the picture. */
export function shifted(frame: Area, by: Point, { width, height }: Size): Area {
  return { ...frame, x: clamp(Math.round(frame.x + by.x), 0, width - frame.w), y: clamp(Math.round(frame.y + by.y), 0, height - frame.h) };
}
