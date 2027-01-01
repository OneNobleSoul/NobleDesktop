// What the pointer does between pressing and letting go. Every gesture ends as one step of the history.
import type { BoardItem } from '$lib/types';
import type { OpenBoard } from './openboard.svelte';
import {
  around, boxBetween, boxOf, handleSpot, hits, inside, isShape, isText, itemAt, moved, overlap, pulled, scaled, straight, type Box, type Handle, type Point,
} from './geometry';
import { sizeOf, sizeKind } from './ink';
import { copies, MAX_POINTS, newId } from './items';
import { extend, finish } from './stroke';
import { style } from './tools.svelte';

/** Position on the board, and in pixels of the stage. */
export interface Pointer extends Point {
  screen: Point;
  pressure: number;
  shift: boolean;
  alt: boolean;
}

export interface Gesture {
  /** Gets all positions since the last call. */
  move(points: Pointer[]): void;
  end(p: Pointer): void;
  cancel(): void;
}

/** Things on the screen that are not part of the board yet. */
export class Sketch {
  frame = $state.raw<Box>();
  item = $state.raw<BoardItem>();
  /** Something is being moved or drawn, so the bars step back. */
  busy = $state(false);
}

/** Pixels the pointer may tremble during a click. */
const STILL = 4;
/** Pixels next to a thin line that still count as touching it. */
export const REACH = 6;
const far = (a: Pointer, b: Pointer) => Math.hypot(a.screen.x - b.screen.x, a.screen.y - b.screen.y) > STILL;
const last = (points: Pointer[]) => points[points.length - 1]!;

export function pan(board: OpenBoard, start: Point): Gesture {
  const view = board.view;
  const move = (p: Pointer) => board.look({ ...view, x: view.x - (p.screen.x - start.x) / view.zoom, y: view.y - (p.screen.y - start.y) / view.zoom });
  return { move: (points) => move(last(points)), end: move, cancel: () => board.look(view) };
}

/** Selects, moves, or draws a frame, depending on where the pointer goes down. */
export function pick(board: OpenBoard, sketch: Sketch, start: Pointer): Gesture {
  const reach = REACH / board.view.zoom;
  const area = around(board.chosen.map(boxOf));
  // The space between selected things belongs to the selection.
  const held = itemAt(board.items, start, reach) ?? (area && !start.shift && inside(area, start) ? null : undefined);
  if (held === undefined) return frame(board, sketch, start);
  if (held && !board.selected.has(held.id)) board.select(start.shift ? [...board.selected, held.id] : [held.id]);
  else if (held && start.shift) {
    board.select([...board.selected].filter((id) => id !== held.id));
    return { move: () => {}, end: () => {}, cancel: () => {} };
  }
  const drag = shift(board, sketch, start);
  return {
    ...drag,
    end(p) {
      drag.end(p);
      if (!far(start, p) && !start.shift && (board.selected.size > 1 || !held)) board.select(held ? [held.id] : []);
    },
  };
}

function shift(board: OpenBoard, sketch: Sketch, start: Pointer): Gesture {
  const before = board.mark();
  let base = board.items;
  let active = false;
  return {
    move(points) {
      const p = last(points);
      if (!active) {
        if (!far(start, p)) return;
        active = sketch.busy = true;
        if (start.alt) {
          const twins = copies(board.chosen, 0, 0);
          base = [...base, ...twins];
          board.select(twins.map((item) => item.id));
        }
      }
      let [dx, dy] = [p.x - start.x, p.y - start.y];
      if (p.shift) [dx, dy] = Math.abs(dx) > Math.abs(dy) ? [dx, 0] : [0, dy];
      board.show(base.map((item) => (board.selected.has(item.id) ? moved(item, dx, dy) : item)));
    },
    end() {
      if (active) board.commit(before);
      sketch.busy = false;
    },
    cancel() {
      if (active) board.show(before.items);
      board.select(before.selected);
      sketch.busy = false;
    },
  };
}

function frame(board: OpenBoard, sketch: Sketch, start: Pointer): Gesture {
  const before = board.selected;
  const boxes = board.items.map((item) => ({ item, box: boxOf(item) }));
  const kept = start.shift ? before : new Set<string>();
  board.select(kept);
  return {
    move(points) {
      const p = last(points);
      if (!sketch.frame && !far(start, p)) return;
      const area = (sketch.frame = boxBetween(start, p));
      board.select([...kept, ...boxes.filter(({ box }) => overlap(area, box)).map(({ item }) => item.id)]);
    },
    end: () => (sketch.frame = undefined),
    cancel() {
      sketch.frame = undefined;
      board.select(before);
    },
  };
}

export function resize(board: OpenBoard, sketch: Sketch, handle: Handle, start: Pointer): Gesture {
  const before = board.mark();
  const chosen = board.chosen;
  const from = around(chosen.map(boxOf))!;
  const only = chosen.length === 1 ? chosen[0] : undefined;
  const min = 10 / board.view.zoom;
  sketch.busy = true;

  function result(item: BoardItem, p: Pointer): BoardItem {
    const [dx, dy] = [p.x - start.x, p.y - start.y];
    if (only?.type === 'arrow') {
      const [a, b] = [handleSpot(from, 'start', only), handleSpot(from, 'end', only)];
      const fixed = handle === 'start' ? b : a;
      const free = handle === 'start' ? a : b;
      let way = { x: free.x + dx - fixed.x, y: free.y + dy - fixed.y };
      if (p.shift) way = straight(way.x, way.y);
      return handle === 'start' ? { ...only, x: fixed.x + way.x, y: fixed.y + way.y, w: -way.x, h: -way.y } : { ...only, w: way.x, h: way.y };
    }
    if (only && isText(only) && (handle === 'e' || handle === 'w')) {
      // Only the line breaks change, the letters keep their size.
      const box = pulled(from, handle, dx, 0, false, (only as { size: number }).size * 2);
      return { ...only, x: box.x, w: box.w } as BoardItem;
    }
    const free = only && isShape(only);
    return scaled(item, from, pulled(from, handle, dx, dy, !free || p.shift, min));
  }

  return {
    move(points) {
      const p = last(points);
      const next = new Map(chosen.map((item) => [item.id, result(item, p)]));
      board.show(before.items.map((item) => next.get(item.id) ?? item));
    },
    end() {
      sketch.busy = false;
      board.commit(before);
    },
    cancel() {
      sketch.busy = false;
      board.show(before.items);
    },
  };
}

export function drawStroke(board: OpenBoard, sketch: Sketch, start: Pointer): Gesture {
  const points: number[] = [];
  const base = { id: newId(), type: 'stroke' as const, color: style.color, size: sizeOf('stroke', style.size.stroke) };
  const distance = 1.6 / board.view.zoom;
  // The end needs one more point.
  const add = (p: Pointer) => points.length < MAX_POINTS - 3 && extend(points, p.x - start.x, p.y - start.y, p.pressure, distance);
  const show = () => (sketch.item = { ...base, x: start.x, y: start.y, points });
  add(start);
  show();
  sketch.busy = true;
  const stop = () => {
    sketch.item = undefined;
    sketch.busy = false;
  };
  return {
    move(all) {
      let grew = false;
      for (const p of all) grew = add(p) || grew;
      if (grew) show();
    },
    end(p) {
      finish(points, p.x - start.x, p.y - start.y);
      stop();
      if (board.add([{ ...base, x: start.x, y: start.y, points }])) board.select([]);
    },
    cancel: stop,
  };
}

export function drawShape(board: OpenBoard, sketch: Sketch, type: 'rect' | 'ellipse' | 'arrow', start: Pointer): Gesture {
  const base = { id: newId(), type, color: style.color, size: sizeOf('line', style.size.line), filled: type !== 'arrow' && style.filled };
  sketch.busy = true;
  function shape(p: Pointer): BoardItem {
    let way = { x: p.x - start.x, y: p.y - start.y };
    if (type === 'arrow') {
      if (p.shift) way = straight(way.x, way.y);
      return { ...base, x: start.x, y: start.y, w: way.x, h: way.y };
    }
    if (p.shift) {
      const side = Math.max(Math.abs(way.x), Math.abs(way.y));
      way = { x: Math.sign(way.x || 1) * side, y: Math.sign(way.y || 1) * side };
    }
    const box = boxBetween(start, { x: start.x + way.x, y: start.y + way.y });
    return { ...base, ...box, w: Math.max(box.w, 1), h: Math.max(box.h, 1) };
  }
  const stop = () => {
    sketch.item = undefined;
    sketch.busy = false;
  };
  return {
    move: (points) => (sketch.item = shape(last(points))),
    end(p) {
      stop();
      // A click without dragging gives a shape of a common size.
      const [w, h] = type === 'arrow' ? [160, 0] : [180, 120];
      const item: BoardItem = far(start, p) ? shape(p) : { ...base, x: start.x - w / 2, y: start.y - h / 2, w, h };
      if (board.add([item])) style.tool = 'select';
    },
    cancel: stop,
  };
}

/** Removes strokes and shapes on the way. Pictures and texts are safe. */
export function erase(board: OpenBoard, sketch: Sketch, start: Pointer): Gesture {
  const before = board.mark();
  const reach = (REACH + 4) / board.view.zoom;
  let at: Point = start;
  board.select([]);
  sketch.busy = true;
  function wipe(p: Point): void {
    const steps = Math.ceil(Math.hypot(p.x - at.x, p.y - at.y) / reach) || 1;
    const way = Array.from({ length: steps }, (_, i) => ({ x: at.x + ((p.x - at.x) * (i + 1)) / steps, y: at.y + ((p.y - at.y) * (i + 1)) / steps }));
    at = p;
    const left = board.items.filter((item) => !(item.type === 'stroke' || isShape(item)) || !way.some((spot) => hits(item, spot, reach)));
    if (left.length < board.items.length) board.show(left);
  }
  wipe(start);
  return {
    move: (points) => points.forEach(wipe),
    end() {
      sketch.busy = false;
      board.commit(before);
    },
    cancel() {
      sketch.busy = false;
      board.show(before.items);
    },
  };
}

/** Two fingers move and zoom at the same time. */
export function pinch(board: OpenBoard, zoomBy: (at: Point, factor: number) => void, a: Point, b: Point): { move(a: Point, b: Point): void } {
  const between = (p: Point, q: Point) => ({ x: (p.x + q.x) / 2, y: (p.y + q.y) / 2 });
  let middle = between(a, b);
  let distance = Math.hypot(a.x - b.x, a.y - b.y);
  return {
    move(p, q) {
      const next = between(p, q);
      const now = Math.hypot(p.x - q.x, p.y - q.y);
      const { view } = board;
      board.look({ ...view, x: view.x - (next.x - middle.x) / view.zoom, y: view.y - (next.y - middle.y) / view.zoom });
      if (distance > 10 && now > 10) zoomBy(next, now / distance);
      [middle, distance] = [next, now];
    },
  };
}

/** A text starts where the pointer is, a note lies around it. */
export const newText = (type: 'text' | 'sticky', at: Point): Extract<BoardItem, { type: 'text' | 'sticky' }> => {
  const kind = sizeKind(type);
  const size = sizeOf(kind, style.size[kind]);
  return type === 'sticky'
    ? { id: newId(), type, x: at.x - 110, y: at.y - 88, w: 220, text: '', color: style.noteColor, size }
    : { id: newId(), type, x: at.x, y: at.y - size * 0.65, w: 0, text: '', color: style.color, size };
};
