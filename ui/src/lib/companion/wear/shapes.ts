import { num } from '../rig/path';

const RAD = Math.PI / 180;

/** Round and fluffy: a circle with a wavy edge. */
export function puff(x: number, y: number, r: number, waves = 9): string {
  const step = (Math.PI * 2) / waves;
  let d = `M${num(x + r)} ${num(y)}`;
  for (let i = 1; i <= waves; i++) {
    const mid = (i - 0.5) * step;
    const end = i * step;
    d += `Q${num(x + Math.cos(mid) * r * 1.26)} ${num(y + Math.sin(mid) * r * 1.26)} ${num(x + Math.cos(end) * r)} ${num(y + Math.sin(end) * r)}`;
  }
  return `${d}Z`;
}

/** The point x, y after a turn around cx, cy, written for a path. */
export function swung(x: number, y: number, cx: number, cy: number, turn: number): string {
  const cos = Math.cos(turn * RAD);
  const sin = Math.sin(turn * RAD);
  return `${num(cx + (x - cx) * cos - (y - cy) * sin)} ${num(cy + (x - cx) * sin + (y - cy) * cos)}`;
}
