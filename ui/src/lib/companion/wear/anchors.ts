// Where things sit on the animal. Head pieces use the space of the head, neck pieces get a
// space of their own: origin on the neck, x to the throat, y to the chest, half the neck is 20 wide.
import type { Build } from '../rig/builds';
import { at, num, type Chain } from '../rig/path';
import type { Rig } from '../rig/rig';

const RAD = Math.PI / 180;
const HALF = 20;
const STEPS = 10;
/** Where bell and bow slide to when a paw is in front of the throat. */
const ASIDE = -14;
/** The search runs from the head down to the middle of the back. */
const LOWEST = 0.45;
/** Free space under the chin, in heads. */
const GAP = 1.13;

export interface NeckAnchor {
  neckT: string;
  /** Where the throat is, and so the bell: -20 to 20. */
  throat: number;
  /** Free space from there to the ground. */
  room: number;
  /** 0 when the head lies on the chest and hides the neck. */
  neckShow: number;
  /** Turn of everything that hangs, in degrees: down on the screen, whatever the body does. */
  swing: number;
  flop: number;
}

const share = (n: number): number => Math.max(0, Math.min(1, n));

/** Turn that points down on the screen, plus a little sway of the tail. Upside down it lies on the chest. */
function hang(turn: number, sway: number, wave: number): number {
  const a = ((((turn + 180) % 360) + 360) % 360) - 180;
  return num(-Math.sign(a) * Math.min(Math.abs(a), 110, 2 * (180 - Math.abs(a))) + Math.sin(sway) * 5 * Math.min(1.6, wave));
}

/** 1 while a front paw at the mouth hides the throat. */
const covered = (r: Readonly<Rig>): number => (r.fnY > r.headY ? share((-80 - r.wrist) / 50) * share((-35 - r.fnY) / 12) : 0);

/** Result of `neckline`, reused for every call. `nx`, `ny` points to the throat. */
const neck = { x: 0, y: 0, nx: 0, ny: 0, size: 1, show: 0, throat: 0, room: 0 };

/** Finds the place where the neck comes out of the head. */
export function neckline(spine: Chain, r: Readonly<Rig>, b: Build): Readonly<typeof neck> {
  const cos = Math.cos(r.headRot * RAD);
  const sin = Math.sin(r.headRot * RAD);
  // Distance from the middle of the head, 1 on its outline.
  const away = (t: number): number => {
    const s = at(spine, t);
    const x = s.x - r.headX;
    const y = s.y - r.headY;
    return Math.hypot((x * cos + y * sin) / b.headW, (y * cos - x * sin) / b.headH);
  };
  let t = 1;
  let before = away(1);
  for (let i = 1; i <= STEPS && before < GAP; i++) {
    const next = 1 - ((1 - LOWEST) * i) / STEPS;
    const now = away(next);
    t = now > GAP ? next + ((t - next) * (now - GAP)) / (now - before) : next;
    before = now;
  }
  const s = at(spine, t);
  const size = s.r / HALF;
  // The bell slides to the lowest point when the neck is level, but not into the ground.
  const level = s.ny * s.ny;
  const floor = r.shadow > 0.5 ? r.lift : 90;
  const front = Math.min(Math.max(0, floor - 15 - s.y) / Math.max(0.05, s.ny * size), HALF * ((0.15 + r.yaw * 0.5) * (1 - level) + 0.9 * level));
  const throat = front + (ASIDE - front) * covered(r);
  return Object.assign(neck, {
    x: s.x, y: s.y, nx: s.nx, ny: s.ny, size, throat,
    show: share((before - 0.92) / 0.14),
    room: Math.min(90, (floor - s.y) / size - s.ny * throat),
  });
}

export function neckAnchor(spine: Chain, r: Readonly<Rig>, sway: number, b: Build, f: NeckAnchor): void {
  const n = neckline(spine, r, b);
  const turn = Math.atan2(n.ny, n.nx) / RAD;
  f.neckT = `translate(${num(n.x)} ${num(n.y)}) rotate(${num(turn)}) scale(${Math.round(n.size * 100) / 100})`;
  f.neckShow = num(n.show);
  f.throat = num(n.throat);
  f.room = num(n.room);
  f.swing = hang(turn + r.rot, sway, r.tailWave);
  f.flop = hang(r.headRot + r.rot, sway, r.tailWave);
}

/** The crown of the head, with room for a hat between the ears. */
export const hatAnchor = (b: Build, yaw: number, pitch: number): string =>
  `translate(${num(yaw * 1.6)} ${num(b.head[1]! + 1 + pitch * 3)}) rotate(${num(yaw * 4)}) scale(${num(b.headW / 4) / 10})`;

/** Glasses go around the eye without touching each other. */
export const lensRadius = (b: Build): number => Math.min(b.eye.x - 3.6, Math.max(11, b.eye.rx + 3.8));
