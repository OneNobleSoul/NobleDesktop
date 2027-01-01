// Sizes of the island in CSS pixels. Everything hangs from the middle of the upper edge.
import { isTauri } from '$lib/ipc';
import type { Rect } from '$lib/types';

/** The window, see `ISLAND_SIZE` in windows.rs. Leaves room for the shadow and for messages. */
export const STAGE = { w: 600, h: 440 };
export const PANEL = { w: 520, h: 300 };
export const CAPSULE_H = 36;
/** Space between the screen edge and the island. */
export const GAP = 6;
/** On a screen lower than this the widgets of a look begin right below the edge. */
export const LOW_SCREEN = 800;
export interface Frame { gap: number; h: number }
/** Space above the island and height of the closed one. It is flatter where there is less room. */
export const frame = (flat: boolean): Frame => (flat ? { gap: 3, h: 32 } : { gap: GAP, h: CAPSULE_H });
/** Opens the island although nothing is to be seen there. `island.rs` has the same size. In the browser the pointer cannot rest at the edge. */
export const EDGE = { w: 280, h: isTauri ? 2 : 8 };
/** Shown where no screen edge stops the pointer. */
export const HANDLE = { w: 72, h: 12 };
export const TOAST = { w: 460, h: 48 };

export interface Point { x: number; y: number }

export interface Shape {
  open: boolean;
  /** Width of the closed island, 0 while there is none. */
  capsule: number;
  /** Opens on touch, otherwise on a click. */
  hover: boolean;
  /** Hangs below a dock that hides itself, away from the screen edge. */
  floating: boolean;
  /** The screen is low. */
  flat: boolean;
  /** Messages with a button. */
  toasts: number;
}

const hang = (width: number, w: number, h: number, y = 0): Rect => ({ x: (width - w) / 2, y, w, h });

/** The areas that take the mouse. All others belong to the windows below. They reach up to the edge, where the pointer ends when it is thrown there. */
export function regions(width: number, shape: Shape): Rect[] {
  const areas: Rect[] = [];
  const { gap, h } = frame(shape.flat);
  if (shape.open) areas.push(hang(width, PANEL.w, gap + PANEL.h));
  else if (shape.capsule) areas.push(hang(width, shape.capsule, gap + h));
  else if (shape.floating) areas.push(hang(width, HANDLE.w, HANDLE.h));
  if (!shape.open && !shape.hover && !shape.floating) areas.push(hang(width, EDGE.w, EDGE.h));
  if (shape.toasts) areas.push(hang(width, TOAST.w, TOAST.h * Math.min(2, shape.toasts), below(shape)));
  return areas;
}

/** True on a button at the right end of the closed island. `button` is its width up to the end. */
export function onButton(width: number, { capsule, flat }: Pick<Shape, 'capsule' | 'flat'>, button: number, p: Point): boolean {
  const { gap, h } = frame(flat);
  return contains({ x: (width + capsule) / 2 - button, y: 0, w: button, h: gap + h }, p);
}

/** Where messages start, below everything else. */
export function below({ open, capsule, flat }: Pick<Shape, 'open' | 'capsule' | 'flat'>): number {
  const { gap, h } = frame(flat);
  return gap + (open ? PANEL.h : capsule ? h : 0) + 10;
}

export const contains = (r: Rect, p: Point): boolean => p.x >= r.x && p.y >= r.y && p.x < r.x + r.w && p.y < r.y + r.h;

/** True where the pointer opens the island, or keeps it open. */
export function reaches(width: number, shape: Shape, p: Point): boolean {
  const areas = regions(width, shape);
  // A message below the closed island is no reason to open it.
  if (!shape.open && shape.toasts) areas.pop();
  return areas.some((area) => contains(area, p)) || contains(hang(width, EDGE.w, EDGE.h), p);
}
