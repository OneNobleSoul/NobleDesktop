// Pixel art from the same skeleton: every cell of a small grid looks up which part of the
// body covers it, then the face is stamped on top cell by cell.
import type { NeckWear, Wear } from '../../types';
import type { Coat } from '../coats';
import { neckline } from '../wear/anchors';
import { pixelGlasses, pixelHat, pixelNape, pixelNeck } from '../wear/pixel-wear';
import type { Build } from './builds';
import { Artist } from './frame';
import { INK } from './inks';
import { at, type Chain } from './path';
import type { Rig } from './rig';

const COLS = 52;
const ROWS = 36;
/** Rig units per cell. */
export const CELL = 6;
const LEFT = -COLS / 2;
const TOP = 1 - ROWS;
const SAMPLES = 9;
const RAD = Math.PI / 180;

/** Parts from back to front. A part in front throws a shade on the one behind. */
const PART = { tail: 1, far: 2, body: 3, leg: 4, arm: 5, neck: 6, hung: 7, tailFront: 8, ear: 9, head: 10, over: 11, hat: 12 } as const;

export class PixelFrame {
  /** One path per ink. */
  readonly d: string[] = Array.from({ length: Object.keys(INK).length + 1 }, () => '');
}

export class PixelArtist {
  private readonly ink = new Uint8Array(COLS * ROWS);
  private readonly part = new Uint8Array(COLS * ROWS);
  private readonly artist: Artist;
  private readonly sx = new Float64Array(SAMPLES);
  private readonly sy = new Float64Array(SAMPLES);
  private readonly sr = new Float64Array(SAMPLES);

  constructor(private readonly build: Build, coat: Coat) {
    this.artist = new Artist(build, coat);
  }

  draw(r: Readonly<Rig>, sway: number, gazeX: number, f: PixelFrame, wear?: Wear): PixelFrame {
    this.ink.fill(0);
    this.part.fill(0);
    const a = this.artist;
    a.pose(r, sway);
    const wrapped = r.tailA > 262;
    if (!wrapped) this.chain(r, a.tail, PART.tail);
    this.chain(r, a.legF, PART.far);
    this.chain(r, a.armF, PART.far);
    this.chain(r, a.spine, PART.body);
    this.chain(r, a.legN, PART.leg);
    this.chain(r, a.armN, PART.arm);
    if (wear && wear.neck !== 'none') this.neck(r, wear.neck);
    if (wrapped) this.chain(r, a.tail, PART.tailFront);
    this.head(r, gazeX, wear);
    if (r.kick > 0.5) this.chain(r, a.legN, PART.over);
    this.shade();
    this.write(f);
    return f;
  }

  /** Rig position to cell, including the turn of the whole body. */
  private col(r: Readonly<Rig>, x: number, y: number): number {
    return (x * Math.cos(r.rot * RAD) - (y - r.pivot) * Math.sin(r.rot * RAD)) / CELL - LEFT;
  }
  private row(r: Readonly<Rig>, x: number, y: number): number {
    return (x * Math.sin(r.rot * RAD) + (y - r.pivot) * Math.cos(r.rot * RAD) + r.pivot - r.lift) / CELL - TOP;
  }

  private set(col: number, row: number, ink: number, part: number): void {
    if (col < 0 || row < 0 || col >= COLS || row >= ROWS) return;
    this.ink[row * COLS + col] = ink;
    this.part[row * COLS + col] = part;
  }

  private chain(r: Readonly<Rig>, c: Chain, part: number): void {
    let x0 = COLS, x1 = 0, y0 = ROWS, y1 = 0;
    for (let i = 0; i < SAMPLES; i++) {
      const s = at(c, i / (SAMPLES - 1));
      const x = this.col(r, s.x, s.y);
      const y = this.row(r, s.x, s.y);
      const radius = s.r / CELL;
      this.sx[i] = x; this.sy[i] = y; this.sr[i] = radius;
      x0 = Math.min(x0, x - radius); x1 = Math.max(x1, x + radius);
      y0 = Math.min(y0, y - radius); y1 = Math.max(y1, y + radius);
    }
    for (let row = Math.max(0, Math.floor(y0)); row <= Math.min(ROWS - 1, Math.ceil(y1)); row++) {
      for (let col = Math.max(0, Math.floor(x0)); col <= Math.min(COLS - 1, Math.ceil(x1)); col++) {
        let best = 1;
        let hit = 0;
        for (let i = 0; i < SAMPLES; i++) {
          const d = Math.hypot(col + 0.5 - this.sx[i]!, row + 0.5 - this.sy[i]!) / this.sr[i]!;
          if (d < best) {
            best = d;
            hit = i;
          }
        }
        if (best < 1) this.set(col, row, this.color(part, hit, col, row), part);
      }
    }
  }

  private color(part: number, sample: number, col: number, row: number): number {
    if (part === PART.far) return INK.far;
    if (part === PART.tail || part === PART.tailFront) return sample % 2 ? INK.stripe : INK.fur;
    if (part !== PART.body) return INK.fur;
    // Across the back: negative on the back, positive on the belly.
    const next = Math.min(SAMPLES - 1, sample + 1);
    const prev = Math.max(0, sample - 1);
    const dx = this.sx[next]! - this.sx[prev]!;
    const dy = this.sy[next]! - this.sy[prev]!;
    const side = ((row + 0.5 - this.sy[sample]!) * dx - (col + 0.5 - this.sx[sample]!) * dy) / (Math.hypot(dx, dy) * this.sr[sample]!);
    if (side > 0.42) return INK.belly;
    return side < -0.1 && sample % 2 === 1 && sample < 7 ? INK.stripe : INK.fur;
  }

  private neck(r: Readonly<Rig>, kind: NeckWear): void {
    const n = neckline(this.artist.spine, r, this.build);
    const put = (col: number, row: number, ink: number) => this.set(col, row, ink, PART.neck);
    const hung = (col: number, row: number, ink: number) => this.set(col, row, ink, PART.hung);
    if (n.show < 0.5) return pixelNape(kind, (x, y) => [Math.floor(this.col(r, r.headX + x, r.headY + y)), Math.floor(this.row(r, r.headX + x, r.headY + y))], put);
    const cell = (x: number, y: number) => {
      const wx = n.x + (n.nx * x - n.ny * y) * n.size;
      const wy = n.y + (n.ny * x + n.nx * y) * n.size;
      return [Math.floor(this.col(r, wx, wy)), Math.floor(this.row(r, wx, wy))] as const;
    };
    pixelNeck(kind, n.throat, cell, put, hung);
  }

  private head(r: Readonly<Rig>, gazeX: number, wear?: Wear): void {
    const cx = this.col(r, r.headX, r.headY);
    const cy = this.row(r, r.headX, r.headY);
    // Turned further than this, a face of so few cells falls apart.
    const lean = Math.max(-0.5, Math.min(0.5, (r.headRot + r.rot) * RAD));
    const w = this.build.headW / CELL;
    const h = this.build.headH / CELL;
    for (const side of [-1, 1]) this.ear(cx, cy, lean, side, r.ears);
    for (let row = Math.floor(cy - h - 1); row <= cy + h + 1; row++) {
      for (let col = Math.floor(cx - w - 1); col <= cx + w + 1; col++) {
        const x = (col + 0.5 - cx) / w;
        const y = (row + 0.5 - cy) / h;
        // Between a circle and a box, which gives cheeks.
        if (Math.abs(x) ** 2.5 + Math.abs(y) ** 2.5 < 1) this.set(col, row, INK.fur, PART.head);
      }
    }
    const yaw = r.yaw + gazeX * 0.25;
    const fx = Math.round(cx - 0.5 + yaw * 2.4);
    const fy = Math.round(cy - 0.5 + r.pitch * 1.6 + 0.4);
    const p = PART.head;
    // On a head that leans far over, the features keep their shape and change their places.
    const far = Math.abs(lean) > 0.35;
    const c = far ? Math.cos(lean) : 1;
    const s = far ? Math.sin(lean) : 0;
    for (const x of [-2, 0, 2]) for (const y of [0, 1]) {
      if (far) this.set(Math.round(cx - 0.5 + x * c + (h - y - 0.5) * s), Math.round(cy - 0.5 + x * s - (h - y - 0.5) * c), INK.stripe, p);
      else this.set(fx + x - Math.round(yaw), Math.round(cy - h) + y, INK.stripe, p);
    }
    const mx = fx + Math.round(-2.5 * s);
    const my = fy + Math.round(2.5 * c - 2.5);
    for (let x = -2; x <= 2; x++) for (let y = 2; y <= 3; y++) this.set(mx + x, my + y, INK.belly, p);
    this.set(mx, my + 2, INK.nose, p);
    this.set(mx - 1, my + 3, INK.dark, p);
    this.set(mx + 1, my + 3, INK.dark, p);
    if (r.mouth > 1) for (let x = -1; x <= 1; x++) for (let y = 3; y <= 5; y++) this.set(mx + x, my + y, x === 0 && y === 4 ? INK.tongue : INK.dark, p);
    else if (r.mouth > 0.2 || r.tongue > 0.3) this.set(mx, my + 4, INK.tongue, p);
    for (const side of [-1, 1]) {
      this.eye(fx + Math.round(side * 3 * c), fy + Math.round(side * 3 * s), r);
      if (r.blush > 0.4) this.set(fx + Math.round(side * 5 * c - 2 * s), fy + Math.round(side * 5 * s + 2 * c), INK.nose, p);
    }
    if (!wear) return;
    const hat = (col: number, row: number, ink: number) => this.set(col, row, ink, PART.hat);
    pixelGlasses(wear.face, [-1, 1].map((side) => [fx + Math.round(side * 3 * c), fy + Math.round(side * 3 * s)] as const), r.eyes >= 0.35, (col, row, ink) => this.set(col, row, ink, p));
    pixelHat(wear.head, Math.round(cx - 0.5 + (h - 1) * s), Math.round(cy - h * c) + 1, hat);
  }

  private eye(x: number, y: number, r: Readonly<Rig>): void {
    const p = PART.head;
    if (r.eyes < 0.35) {
      const up = r.smile > 0 ? -1 : 1;
      this.set(x - 1, y, INK.dark, p);
      this.set(x, y + up, INK.dark, p);
      this.set(x + 1, y, INK.dark, p);
      return;
    }
    for (let i = -1; i <= 1; i++) {
      this.set(x, y + i, INK.dark, p);
      this.set(x - 1, y + i, INK.dark, p);
    }
    this.set(x - 1, y - 1, INK.white, p);
  }

  private ear(cx: number, cy: number, lean: number, side: number, up: number): void {
    const flat = Math.max(0, -up);
    const far = Math.abs(lean) > 0.35;
    const baseX = cx + (far ? side * 3.7 * Math.cos(lean) + 2.6 * Math.sin(lean) : side * 3.7);
    const baseY = cy + (far ? side * 3.7 * Math.sin(lean) - 2.6 * Math.cos(lean) : -2.6);
    const turn = lean + side * (0.25 + flat * 0.5);
    for (let row = Math.floor(baseY - 6); row <= baseY + (far ? 3 : 1); row++) {
      for (let col = Math.floor(baseX - 6); col <= baseX + 6; col++) {
        const dx = col + 0.5 - baseX;
        const dy = row + 0.5 - baseY;
        const x = dx * Math.cos(turn) + dy * Math.sin(turn);
        const y = dy * Math.cos(turn) - dx * Math.sin(turn);
        if (y > 1 || y < -5.2) continue;
        const half = 2.7 * (1 + y / 5.6);
        if (Math.abs(x) < half) this.set(col, row, Math.abs(x) < half - 1.15 && y > -3.6 ? INK.inner : INK.fur, PART.ear);
      }
    }
  }

  private shade(): void {
    const { ink, part } = this;
    for (let i = 0; i < ink.length; i++) {
      const own = part[i]!;
      const col = i % COLS;
      const around = Math.max(col > 0 ? part[i - 1]! : 0, col < COLS - 1 ? part[i + 1]! : 0, part[i - COLS] ?? 0, part[i + COLS] ?? 0);
      if (own === 0) {
        if (around > 0) ink[i] = INK.outline;
      } else if ((around === PART.hat && own >= PART.ear && own < PART.hat) || (around === PART.hung && own < PART.hung)) ink[i] = INK.outline;
      else if (around === PART.over && own >= PART.ear && own < PART.over) ink[i] = INK.far;
      else if (around > own && own >= PART.body && own !== PART.ear && ink[i] !== INK.inner) ink[i] = around === PART.tailFront ? INK.far : ink[i] === INK.fur ? INK.low : ink[i]!;
    }
  }

  private write(f: PixelFrame): void {
    f.d.fill('');
    for (let row = 0; row < ROWS; row++) {
      let start = 0;
      for (let col = 1; col <= COLS; col++) {
        const ink = this.ink[row * COLS + start]!;
        if (col < COLS && this.ink[row * COLS + col] === ink) continue;
        if (ink) f.d[ink] += `M${(start + LEFT) * CELL} ${(row + TOP) * CELL}h${(col - start) * CELL}v${CELL}h${(start - col) * CELL}z`;
        start = col;
      }
    }
  }
}
