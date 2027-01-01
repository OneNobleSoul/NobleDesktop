// Pure geometry of the overlay: where the animal can be touched and where its bubble goes.
import type { Pose } from '$lib/companion/skins';
import type { Rect } from '$lib/types';

/** Height of the animal in px at normal size. */
export const BASE_SIZE = 96;
/** Areas that accept the mouse are this much larger, so it stays in them while the animal moves. */
export const PAD = 6;
/** Height of the paws in the drawing, as part of its size. */
export const PAWS = 0.94;

/** Touchable part of the square drawing per pose, facing right: x, y, w, h as fractions. */
const BODY: Record<Pose, readonly [number, number, number, number]> = {
  sit: [0.24, 0.12, 0.56, 0.84], happy: [0.24, 0.12, 0.56, 0.84], alert: [0.22, 0.06, 0.56, 0.9], groom: [0.24, 0.14, 0.58, 0.82],
  walk: [0.16, 0.18, 0.78, 0.78], run: [0.14, 0.24, 0.84, 0.72], jump: [0.1, 0.1, 0.86, 0.86], fall: [0.12, 0.14, 0.82, 0.82],
  sleep: [0.2, 0.52, 0.7, 0.44], loaf: [0.2, 0.32, 0.66, 0.64], stretch: [0.24, 0.3, 0.72, 0.66], hang: [0.28, 0.04, 0.5, 0.9],
  eat: [0.18, 0.36, 0.8, 0.6], bat: [0.24, 0.1, 0.58, 0.86], roll: [0.04, 0.42, 0.9, 0.54], yawn: [0.24, 0.1, 0.56, 0.86], scratch: [0.24, 0.2, 0.58, 0.76],
};

/** `x` is the middle and `y` the paws of the animal. */
export function bodyRect(pose: Pose, right: boolean, x: number, y: number, size: number): Rect {
  const [bx, by, bw, bh] = BODY[pose];
  return { x: x - size / 2 + (right ? bx : 1 - bx - bw) * size, y: y - size * PAWS + by * size, w: bw * size, h: bh * size };
}

export interface Spot { x: number; y: number; side: 'above' | 'left' | 'right' | 'alone'; /** Position of the tip along the edge that points at the animal. */ tip: number }

const GAP = 12;
const EDGE = 10;
const clamp = (n: number, min: number, max: number): number => Math.max(min, Math.min(Math.max(min, max), n));

/** Above the head if there is room, otherwise beside it. */
export function bubbleSpot(body: Rect, w: number, h: number, width: number, height: number): Spot {
  const cx = body.x + body.w / 2;
  if (body.y - h - GAP >= EDGE) {
    const x = clamp(cx - w / 2, EDGE, width - w - EDGE);
    return { x, y: body.y - h - GAP, side: 'above', tip: clamp(cx - x, 22, w - 22) };
  }
  const y = clamp(body.y, EDGE, height - h - EDGE);
  const tip = clamp(body.y + body.h * 0.3 - y, 18, h - 18);
  const room = width - (body.x + body.w);
  return room > body.x ? { x: Math.min(body.x + body.w + GAP, width - w - EDGE), y, side: 'right', tip } : { x: Math.max(EDGE, body.x - w - GAP), y, side: 'left', tip };
}

/** True when the areas differ enough to tell the backend. */
export function moved(a: readonly Rect[], b: readonly Rect[], tolerance = 6): boolean {
  if (a.length !== b.length) return true;
  return a.some((r, i) => {
    const o = b[i]!;
    return Math.max(Math.abs(r.x - o.x), Math.abs(r.y - o.y), Math.abs(r.w - o.w), Math.abs(r.h - o.h)) > tolerance;
  });
}
