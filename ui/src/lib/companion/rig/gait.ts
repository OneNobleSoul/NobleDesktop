// Leg cycles. The phase comes from the distance walked, so paws do not slide on the ground.
import type { Rig } from './rig';

const TAU = Math.PI * 2;
const WALK = { reach: 15, ground: 0.6, lift: 9 };
const RUN = { reach: 30, ground: 0.34, lift: 15 };

/** Distance in rig units that one full cycle covers. */
export const stride = (run: boolean, hops: boolean): number => {
  const g = run || hops ? RUN : WALK;
  return ((2 * g.reach) / g.ground) * (run || !hops ? 1 : 0.45);
};

/** Paw position in its cycle: on the ground it moves back, in the air it swings forward. */
export const paw = { x: 0, y: 0 };
export function cycle(phase: number, reach: number, ground: number, lift: number): typeof paw {
  const p = phase - Math.floor(phase);
  if (p < ground) {
    paw.x = reach * (1 - (2 * p) / ground);
    paw.y = 0;
  } else {
    const q = (p - ground) / (1 - ground);
    paw.x = -reach + 2 * reach * q * q * (3 - 2 * q);
    paw.y = -Math.sin(q * Math.PI) * lift;
  }
  return paw;
}

/** Four-beat walk: hind, front, other hind, other front. */
export function step(r: Rig, phase: number, k: number): void {
  const { reach, ground, lift } = WALK;
  let p = cycle(phase, reach, ground, lift);
  r.hnX += p.x * k; r.hnY += p.y * k;
  p = cycle(phase + 0.25, reach, ground, lift);
  r.fnX += p.x * k; r.fnY += p.y * k;
  p = cycle(phase + 0.5, reach, ground, lift);
  r.hfX += p.x * k; r.hfY += p.y * k;
  p = cycle(phase + 0.75, reach, ground, lift);
  r.ffX += p.x * k; r.ffY += p.y * k;
  const bob = Math.sin(phase * TAU * 2);
  r.hipY += bob * 1.1 * k;
  r.chestY -= bob * 1.1 * k;
  r.headY -= bob * 1.5 * k;
  r.headX += Math.cos(phase * TAU * 2) * 1.2 * k;
}

/** Gallop: the back folds and opens, all paws leave the ground once per cycle. */
export function gallop(r: Rig, phase: number, k: number, size: number): void {
  const { ground } = RUN;
  const reach = RUN.reach * size;
  const lift = RUN.lift * (0.4 + size * 0.6);
  let p = cycle(phase, reach, ground, lift);
  r.hnX += p.x * k; r.hnY += p.y * k;
  p = cycle(phase - 0.07, reach, ground, lift);
  r.hfX += p.x * k; r.hfY += p.y * k;
  p = cycle(phase + 0.5, reach, ground, lift);
  r.fnX += p.x * k; r.fnY += p.y * k;
  p = cycle(phase + 0.41, reach, ground, lift);
  r.ffX += p.x * k; r.ffY += p.y * k;
  // Stretched long while all paws are out, folded with a round back half a cycle later.
  const long = Math.cos((phase - 0.42) * TAU);
  const s = k * (0.35 + size * 0.65);
  r.chestX += long * 4 * s;
  r.hipX -= long * 5 * s;
  r.midY += (long * 5 - 4) * s;
  r.hipY += Math.sin(phase * TAU) * 3 * s;
  r.chestY -= Math.sin(phase * TAU) * 3 * s;
  r.headX += long * 4 * s;
  r.headY -= Math.sin(phase * TAU + 0.5) * 2.5 * s;
  r.lift += (1 - Math.cos((phase * 2 - 0.35) * TAU)) * 2.4 * s;
  r.tailA += Math.sin(phase * TAU) * 7 * s;
}
