// One picture: takes a rig and writes the path strings of all parts.
import type { Coat } from '../coats';
import type { Build } from './builds';
import { FaceArtist, FaceFrame } from './face';
import { at, Chain, edge, joint, num, outline } from './path';
import * as pattern from './pattern';
import type { Rig } from './rig';
import { neckAnchor } from '../wear/anchors';

const RAD = Math.PI / 180;
const TAIL_POINTS = 7;
const CAT_RUMP = [0.7, 0.15] as const;
const TOES = [-0.28, 0.32] as const;

export class Frame extends FaceFrame {
  whole = '';
  shadowX = 0; shadowW = 0; shadowO = 0;
  body = ''; belly = ''; ruffT = '';
  tail = ''; tailTip = ''; tailRings = ''; tailFront = false;
  /** Asleep, the tail covers the nose. */
  tailOver = false;
  armN = ''; armF = ''; legN = ''; legF = '';
  /** A paw at the mouth is drawn over the head, with a contour from the elbow on. */
  armOver = false; armEdge = '';
  /** So is a hind leg that scratches the ear. */
  legOver = false;
  sockArmN = ''; sockArmF = ''; sockLegN = ''; sockLegF = '';
  /** Strength of the contour lines inside the body. */
  contour = 0;
  neckX = 0; neckY = 0;
  neckT = ''; neckShow = 0; throat = 0; room = 0; swing = 0;
  armLine = ''; legLine = ''; toes = ''; thigh = ''; legToes = '';
  stripes = ''; bands = ''; legBands = ''; rings = ''; cores = ''; stars = '';
  patches: string[] = [];
}

export class Artist {
  readonly spine = new Chain(5);
  readonly tail = new Chain(TAIL_POINTS);
  readonly armN = new Chain(4);
  readonly armF = new Chain(4);
  readonly legN = new Chain(5);
  readonly legF = new Chain(5);
  private readonly under = new Chain(5);
  private readonly face: FaceArtist;

  constructor(readonly build: Build, private readonly coat: Coat) {
    this.face = new FaceArtist(build);
  }

  /** `sway` runs the tail wave, in radians. The gaze moves pupils and head, -1 to 1. */
  draw(r: Readonly<Rig>, sway: number, gazeX: number, gazeY: number, f: Frame): Frame {
    this.pose(r, sway);
    f.whole = `translate(0 ${num(-r.lift)}) rotate(${num(r.rot)} 0 ${num(r.pivot)}) scale(${num((1 + r.squash) * 100) / 100} ${num((1 - r.squash) * 100) / 100})`;
    f.shadowX = num((r.hipX + r.chestX) / 2 + 4);
    f.shadowW = num(Math.abs(r.chestX - r.hipX) * 0.5 + 36);
    f.shadowO = num(r.shadow);
    f.body = outline(this.spine);
    f.tail = outline(this.tail);
    f.tailFront = r.tailA > 262 || (this.build.tailOnBack === true && r.shadow > 0.5 && r.chestX > r.hipX);
    f.tailOver = r.tailA > 262 && r.eyes < 0.14;
    f.armN = outline(this.armN);
    f.armF = outline(this.armF);
    f.legN = outline(this.legN);
    f.legF = outline(this.legF);
    f.armOver = r.fnY < -45 && r.fnY > r.headY && r.wrist < -90;
    f.armEdge = f.armOver ? outline(this.armN, 0.34, 1, 0, true) : '';
    f.legOver = r.kick > 0.5;
    f.thigh = f.legOver ? outline(this.legN, 0, 0.06) : '';
    f.contour = num(0.42 - r.tuck * 0.24);
    f.neckX = num(r.headX);
    f.neckY = num(r.headY + this.build.headH * 0.86);
    neckAnchor(this.spine, r, sway, this.build, f);
    f.armLine = edge(this.armN, 1, 0.26, 0.82);
    // Sitting, the thigh disappears behind the front leg and a line would only be a scratch.
    f.legLine = r.foot > 60 && r.foot < 120 && r.fnY > -30 ? '' : edge(this.legN, -1, 0.03, 0.62);
    f.legToes = toes(this.legN);
    f.toes = toes(this.armN) + (f.legOver ? '' : f.legToes);
    this.markings(r, f);
    this.face.draw(r, gazeX, gazeY, f);
    return f;
  }

  private markings(r: Readonly<Rig>, f: Frame): void {
    const c = this.coat;
    if (c.belly) f.belly = outline(this.under);
    if (c.ruff || c.fluff) {
      // With the head on the ground it disappears under the cheek.
      const low = Math.max(0, Math.min(1, 1 - (r.chestY - r.headY) / 12));
      const s = at(this.spine, 0.84 + low * 0.16);
      const turn = Math.atan2(s.ny, s.nx) / RAD - 90;
      f.ruffT = `translate(${num(s.x + s.nx * s.r * 0.3)} ${num(s.y + s.ny * s.r * 0.3)}) rotate(${num(turn * 0.8)}) scale(${num((s.r * (1 - low * 0.7)) / 1.9) / 10})`;
    }
    if (c.tip) f.tailTip = outline(this.tail, 0.62, 1, 0.3, true);
    if (c.socks) {
      const reach = c.sockTo ?? 0.4;
      f.sockArmN = outline(this.armN, 0.9 - reach, 1, 0.3, true);
      f.sockArmF = outline(this.armF, 0.9 - reach, 1, 0.3, true);
      f.sockLegN = outline(this.legN, 0.95 - reach * 0.9, 1, 0.3, true);
      f.sockLegF = outline(this.legF, 0.95 - reach * 0.9, 1, 0.3, true);
    }
    if (c.rings) f.tailRings = pattern.bands(this.tail, 0.22, 0.98, 7);
    if (c.stripes) f.stripes = pattern.stripes(this.spine);
    if (c.rosettes) {
      f.rings = pattern.rosettes(this.spine, false);
      f.cores = pattern.rosettes(this.spine, true);
    }
    if (c.stripes || c.rosettes) {
      f.bands = pattern.bands(this.armN, 0.38, 0.62, 2);
      f.legBands = f.legOver ? pattern.bands(this.legN, 0.52, 0.72, 2) : '';
    }
    if (c.finish === 'galaxy') f.stars = pattern.stars(this.spine, 26, 5);
    if (c.patches) for (let i = 0; i < c.patches.length; i++) f.patches[i] = pattern.patch(this.spine, c.patches[i]!);
  }

  /** Places all chains. Used by the pixel version as well. */
  pose(r: Readonly<Rig>, sway: number): void {
    const b = this.build;
    const g = b.girth;
    const dx = r.chestX - r.hipX;
    const dy = r.chestY - r.hipY;
    const len = Math.hypot(dx, dy) || 1;
    // Normal of the back, pointing to the belly.
    const nx = -dy / len;
    const ny = dx / len;
    this.spine.clear()
      .add(r.hipX, r.hipY, r.hipR * g)
      .add((r.hipX + r.chestX) / 2 + nx * r.midY, (r.hipY + r.chestY) / 2 + ny * r.midY, r.midR * g)
      .add(r.chestX, r.chestY, r.chestR * g)
      .add(r.chestX + (r.headX - r.chestX) * 0.6, r.chestY + (r.headY - r.chestY) * 0.6, r.chestR * 0.8 * g);
    this.under.clear();
    for (let i = 0; i < 4; i++) {
      const s = at(this.spine, i / 3);
      this.under.add(s.x + s.nx * s.r * 0.98, s.y + s.ny * s.r * 0.98, s.r * 0.52 * (1 - r.tuck));
    }
    // Tucked limbs get short bones, otherwise elbows would poke out of the fur.
    const bone = 24 * (1 - r.tuck * 0.72);
    this.arm(this.armF, r.chestX + 11, r.chestY + 6, r.ffX, r.ffY, r.wrist * 0.6, bone);
    this.arm(this.armN, r.chestX + 1, r.chestY + 6, r.fnX, r.fnY, r.wrist, bone);
    this.leg(this.legF, r.hipX + 13, r.hipY + 3, r.hfX, r.hfY, r, r.haunch - 3, 0);
    this.leg(this.legN, r.hipX + 3, r.hipY + 3, r.hnX, r.hnY, r, r.haunch, r.kick);

    const step = b.tail.len / (TAIL_POINTS - 1);
    let a = r.tailA;
    // Lying down, the tail leaves the body at the back, whatever the species.
    const [back, up] = r.tailA > 262 || r.shadow < 0.5 ? CAT_RUMP : b.rump;
    let x = r.hipX - (nx * up + (dx / len) * back) * r.hipR;
    let y = r.hipY - (ny * up + (dy / len) * back) * r.hipR;
    const floor = r.shadow > 0.5 ? r.lift : 60;
    this.tail.clear();
    for (let i = 0; i < TAIL_POINTS; i++) {
      const radius = b.tail.r[i]!;
      // The ground holds the tail up, so a sitting animal lays it down by itself.
      this.tail.add(x, Math.min(y, floor - radius), radius);
      const k = i / (TAIL_POINTS - 1);
      a += r.tailB + (r.tailC - r.tailB) * k + Math.sin(sway - i * 0.75) * 7 * r.tailWave * (0.3 + k);
      x += Math.cos(a * RAD) * step;
      y -= Math.sin(a * RAD) * step;
    }
  }

  private arm(c: Chain, sx: number, sy: number, px: number, py: number, wrist: number, bone: number): void {
    const [r0, r1, r2, r3] = this.build.arm;
    const ay = py - r3 - 1;
    const elbow = joint(sx, sy, px, ay, bone, bone, 1);
    c.clear().add(sx, sy, r0).add(elbow.x, elbow.y, r1).add(px, ay, r2);
    c.add(px + Math.cos(wrist * RAD) * 7, ay + Math.sin(wrist * RAD) * 7 + (wrist === 0 ? 1 : 0), r3);
  }

  private leg(c: Chain, hx: number, hy: number, px: number, py: number, r: Readonly<Rig>, haunch: number, kick: number): void {
    const [r1, r2, r3, r4] = this.build.leg;
    const by = py - r3;
    const foot = (r.foot + (170 - r.foot) * kick) * RAD;
    const toe = (r.toe - 70 * kick) * RAD;
    const kx = px - Math.sin(foot) * 17;
    const ky = by - Math.cos(foot) * 17;
    const knee = joint(hx, hy, kx, ky, 24, 21, 2 * kick - 1);
    c.clear().add(hx, hy, haunch).add(knee.x, knee.y, r1).add(kx, ky, r2).add(px, by, r3);
    c.add(px + Math.cos(toe) * 7, by + Math.sin(toe) * 7, r4);
  }
}

/** Two short lines that split a paw into toes. */
function toes(c: Chain): string {
  const last = c.n - 1;
  const x = c.x[last]!;
  const y = c.y[last]!;
  const r = c.r[last]!;
  const dx = x - c.x[last - 1]!;
  const dy = y - c.y[last - 1]!;
  const l = Math.hypot(dx, dy) || 1;
  const ux = dx / l;
  const uy = dy / l;
  let d = '';
  for (const k of TOES) {
    d += `M${num(x + ux * r * 0.35 - uy * r * k)} ${num(y + uy * r * 0.35 + ux * r * k)}l${num(ux * r * 0.5)} ${num(uy * r * 0.5 + 0.6)}`;
  }
  return d;
}
