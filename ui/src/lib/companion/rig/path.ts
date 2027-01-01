// Turns a few control points into smooth SVG outlines. Scratch buffers are shared, so a
// frame costs strings but no arrays.

const STEPS = 4;
const MAX = 64;
const lx = new Float64Array(MAX);
const ly = new Float64Array(MAX);
const rx = new Float64Array(MAX);
const ry = new Float64Array(MAX);

export const num = (n: number): number => Math.round(n * 10) / 10;

/** Centre line with a radius at every point: a limb, a tail or the whole body. */
export class Chain {
  readonly x: Float64Array;
  readonly y: Float64Array;
  readonly r: Float64Array;
  n = 0;

  constructor(max: number) {
    this.x = new Float64Array(max);
    this.y = new Float64Array(max);
    this.r = new Float64Array(max);
  }
  clear(): this {
    this.n = 0;
    return this;
  }
  add(x: number, y: number, r: number): this {
    this.x[this.n] = x;
    this.y[this.n] = y;
    this.r[this.n] = r;
    this.n++;
    return this;
  }
}

/** Catmull-Rom through four values. The curve runs from `b` to `c`. */
const spline = (a: number, b: number, c: number, d: number, t: number): number =>
  0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t * t * t);

const slope = (a: number, b: number, c: number, d: number, t: number): number =>
  0.5 * (c - a + 2 * (2 * a - 5 * b + 4 * c - d) * t + 3 * (3 * b - a - 3 * c + d) * t * t);

/** Result of `at`, reused for every call. */
export const spot = { x: 0, y: 0, r: 0, nx: 0, ny: 0 };

/** Point on the chain, `t` from 0 to 1, with the unit normal on the right-hand side of the direction. */
export function at(c: Chain, t: number): typeof spot {
  const last = c.n - 1;
  const f = Math.min(Math.max(t, 0), 1) * last;
  const i = Math.min(Math.floor(f), last - 1);
  const k = f - i;
  const { x, y, r } = c;
  const x1 = x[i]!, x2 = x[i + 1]!, y1 = y[i]!, y2 = y[i + 1]!, r1 = r[i]!, r2 = r[i + 1]!;
  const x0 = i > 0 ? x[i - 1]! : 2 * x1 - x2;
  const y0 = i > 0 ? y[i - 1]! : 2 * y1 - y2;
  const r0 = i > 0 ? r[i - 1]! : r1;
  const x3 = i + 2 <= last ? x[i + 2]! : 2 * x2 - x1;
  const y3 = i + 2 <= last ? y[i + 2]! : 2 * y2 - y1;
  const r3 = i + 2 <= last ? r[i + 2]! : r2;
  const dx = slope(x0, x1, x2, x3, k);
  const dy = slope(y0, y1, y2, y3, k);
  const len = Math.hypot(dx, dy) || 1;
  spot.x = spline(x0, x1, x2, x3, k);
  spot.y = spline(y0, y1, y2, y3, k);
  spot.r = Math.max(0.2, spline(r0, r1, r2, r3, k));
  spot.nx = -dy / len;
  spot.ny = dx / len;
  return spot;
}

/**
 * Outline around a part of the chain. `grow` widens it, `cut` ends the start flat instead
 * of round, which is how a sock meets the leg.
 */
export function outline(c: Chain, from = 0, to = 1, grow = 0, cut = false): string {
  const count = Math.max(3, Math.ceil((c.n - 1) * STEPS * (to - from))) + 1;
  let startR = 0;
  let endR = 0;
  for (let i = 0; i < count; i++) {
    const s = at(c, from + ((to - from) * i) / (count - 1));
    const r = Math.max(0.2, s.r + grow);
    if (i === 0) startR = r;
    endR = r;
    lx[i] = s.x + s.nx * r;
    ly[i] = s.y + s.ny * r;
    rx[i] = s.x - s.nx * r;
    ry[i] = s.y - s.ny * r;
  }
  let d = `M${num(lx[0]!)} ${num(ly[0]!)}`;
  for (let i = 1; i < count - 1; i++) {
    d += `Q${num(lx[i]!)} ${num(ly[i]!)} ${num((lx[i]! + lx[i + 1]!) / 2)} ${num((ly[i]! + ly[i + 1]!) / 2)}`;
  }
  d += `L${num(lx[count - 1]!)} ${num(ly[count - 1]!)}A${num(endR)} ${num(endR)} 0 0 0 ${num(rx[count - 1]!)} ${num(ry[count - 1]!)}`;
  for (let i = count - 2; i > 0; i--) {
    d += `Q${num(rx[i]!)} ${num(ry[i]!)} ${num((rx[i]! + rx[i - 1]!) / 2)} ${num((ry[i]! + ry[i - 1]!) / 2)}`;
  }
  d += `L${num(rx[0]!)} ${num(ry[0]!)}`;
  return `${d}${cut ? '' : `A${num(startR)} ${num(startR)} 0 0 0 ${num(lx[0]!)} ${num(ly[0]!)}`}Z`;
}

/** Open line along one side of the chain, 1 for the side of the normal, -1 for the other. */
export function edge(c: Chain, side: 1 | -1, from: number, to: number): string {
  const count = Math.max(3, Math.ceil((c.n - 1) * STEPS * (to - from))) + 1;
  for (let i = 0; i < count; i++) {
    const s = at(c, from + ((to - from) * i) / (count - 1));
    lx[i] = s.x + s.nx * s.r * side;
    ly[i] = s.y + s.ny * s.r * side;
  }
  let d = `M${num(lx[0]!)} ${num(ly[0]!)}`;
  for (let i = 1; i < count - 1; i++) {
    d += `Q${num(lx[i]!)} ${num(ly[i]!)} ${num((lx[i]! + lx[i + 1]!) / 2)} ${num((ly[i]! + ly[i + 1]!) / 2)}`;
  }
  return d;
}

/** Smooth closed curve through `count` points given as x, y pairs. */
export function closed(p: ArrayLike<number>, count = p.length / 2): string {
  const px = (i: number) => p[((i + count) % count) * 2]!;
  const py = (i: number) => p[((i + count) % count) * 2 + 1]!;
  let d = `M${num(px(0))} ${num(py(0))}`;
  for (let i = 0; i < count; i++) {
    const x1 = px(i) + (px(i + 1) - px(i - 1)) / 6;
    const y1 = py(i) + (py(i + 1) - py(i - 1)) / 6;
    const x2 = px(i + 1) - (px(i + 2) - px(i)) / 6;
    const y2 = py(i + 1) - (py(i + 2) - py(i)) / 6;
    d += `C${num(x1)} ${num(y1)} ${num(x2)} ${num(y2)} ${num(px(i + 1))} ${num(py(i + 1))}`;
  }
  return `${d}Z`;
}

/** Joint between `a` and `b` for two bones. `bend` 1 or -1 chooses the side. Writes to `spot`. */
export function joint(ax: number, ay: number, bx: number, by: number, l1: number, l2: number, bend: number): typeof spot {
  const dx = bx - ax;
  const dy = by - ay;
  const dist = Math.max(1, Math.hypot(dx, dy));
  const reach = Math.min(dist, (l1 + l2) * 0.999);
  // Ends closer together than the bones allow would throw the joint far away.
  const along = Math.max(-l1, Math.min(l1, (l1 * l1 - l2 * l2 + reach * reach) / (2 * reach)));
  const off = dist > l1 + l2 ? 0 : Math.sqrt(Math.max(0, l1 * l1 - along * along)) * bend;
  const k = dist > l1 + l2 ? (dist * l1) / (l1 + l2) : along;
  spot.x = ax + (dx / dist) * k + (-dy / dist) * off;
  spot.y = ay + (dy / dist) * k + (dx / dist) * off;
  return spot;
}
