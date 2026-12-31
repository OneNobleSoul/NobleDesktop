// Markings that stick to the body: they are defined along and across the back and follow
// every bend of it.
import type { Patch } from '../coats';
import { at, closed, num, spot, type Chain } from './path';

const pts = new Float64Array(24);
const BODY = 100;

/** Point on the body: `u` along the back, `v` from the back (-1) to the belly (1). */
function onBody(spine: Chain, u: number, v: number): typeof spot {
  const s = at(spine, u);
  const over = u < 0 ? u : u > 1 ? u - 1 : 0;
  const x = s.x + s.ny * over * BODY + s.nx * s.r * v;
  s.y = s.y - s.nx * over * BODY + s.ny * s.r * v;
  s.x = x;
  return s;
}

function put(spine: Chain, i: number, u: number, v: number): void {
  const s = onBody(spine, u, v);
  pts[i * 2] = s.x;
  pts[i * 2 + 1] = s.y;
}

/** Repeatable pseudo random number, 0..1. */
export const noise = (n: number): number => {
  const x = Math.sin(n * 127.1 + 3.7) * 43758.5453;
  return x - Math.floor(x);
};

export function patch(spine: Chain, p: Patch, scale = 1): string {
  const seed = (p.seed ?? 0) * 17;
  for (let i = 0; i < 9; i++) {
    const a = (i / 9) * Math.PI * 2;
    const k = (0.82 + noise(seed + i) * 0.36) * scale;
    put(spine, i, p.u + Math.cos(a) * p.ru * k, p.v + Math.sin(a) * p.rv * k);
  }
  return closed(pts, 9);
}

/** Tapered bands from the back down the side. */
const STRIPES = [-0.07, 0.1, 0.27, 0.44, 0.6] as const;
export function stripes(spine: Chain): string {
  let d = '';
  for (let i = 0; i < STRIPES.length; i++) {
    const u = STRIPES[i]!;
    const end = i % 2 ? 0.02 : 0.3;
    const w = 0.03;
    put(spine, 0, u - w, -1.15);
    put(spine, 1, u + w, -1.15);
    put(spine, 2, u + w + 0.018, -0.5);
    put(spine, 3, u + 0.045, end);
    put(spine, 4, u - w + 0.022, -0.45);
    d += closed(pts, 5);
  }
  return d;
}

/** Dark back line and open rings with a warm core. */
const ROSETTES = [
  [0.0, -0.45], [0.05, 0.25], [0.15, -0.75], [0.19, -0.1], [0.24, 0.5], [0.31, -0.55], [0.36, 0.08], [0.45, -0.8], [0.48, -0.25], [0.52, 0.38],
  [0.6, -0.6], [0.65, 0.0], [0.73, -0.45], [0.78, 0.2], [-0.12, -0.05],
] as const;
export function rosettes(spine: Chain, core: boolean): string {
  let d = '';
  for (let i = 0; i < ROSETTES.length; i++) {
    const [u, v] = ROSETTES[i]!;
    for (let k = 0; k < 6; k++) {
      const a = (k / 6) * Math.PI * 2;
      const size = (core ? 0.5 : 1) * (0.85 + noise(i * 9 + k) * 0.35);
      put(spine, k, u + Math.cos(a) * 0.045 * size + (core ? 0.006 : 0), v + Math.sin(a) * 0.19 * size + (core ? 0.03 : 0));
    }
    d += closed(pts, 6);
  }
  return d;
}

/** Bands across a limb or the tail, drawn as lines. */
export function bands(c: Chain, from: number, to: number, count: number): string {
  let d = '';
  for (let i = 0; i < count; i++) {
    const s = at(c, from + ((to - from) * i) / Math.max(1, count - 1));
    const r = s.r * 0.98;
    // Bent towards the tip, as bands on a round shape are.
    const bx = s.x + s.ny * r * 0.35;
    const by = s.y - s.nx * r * 0.35;
    d += `M${num(s.x + s.nx * r)} ${num(s.y + s.ny * r)}Q${num(bx)} ${num(by)} ${num(s.x - s.nx * r)} ${num(s.y - s.ny * r)}`;
  }
  return d;
}

/** Star positions for the galaxy fur, fixed to the body. */
export function stars(spine: Chain, count: number, seed: number): string {
  let d = '';
  for (let i = 0; i < count; i++) {
    const s = onBody(spine, noise(seed + i * 3) * 1.15 - 0.15, noise(seed + i * 3 + 1) * 1.7 - 0.85);
    const r = 0.5 + noise(seed + i * 3 + 2) * 0.9;
    d += `M${num(s.x - r)} ${num(s.y)}a${num(r)} ${num(r)} 0 1 0 ${num(r * 2)} 0a${num(r)} ${num(r)} 0 1 0 ${num(-r * 2)} 0Z`;
  }
  return d;
}
