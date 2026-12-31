// Pixel art from the same skeleton: every cell of a small grid looks up which part of the
// body covers it, then the face is stamped on top cell by cell.
import type { Coat } from '../coats';
import type { Build } from './builds';
import { mix, tones } from './colors';
import { Artist } from './frame';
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

/** Ink names in drawing order. 0 stays empty. */
const INK = { outline: 1, fur: 2, low: 3, far: 4, stripe: 5, belly: 6, inner: 7, dark: 8, white: 9, nose: 10, tongue: 11 } as const;
/** Parts from back to front. A part in front throws a shade on the one behind. */
const PART = { tail: 1, far: 2, body: 3, leg: 4, arm: 5, tailFront: 6, ear: 7, head: 8 } as const;

export class PixelFrame {
  /** One path per ink. */
  readonly d: string[] = Array.from({ length: 12 }, () => '');
}

export const pixelInks = (c: Coat): string[] => {
  const t = tones(c.fur);
  return ['none', c.rim, c.fur, mix(c.fur, t.low, 0.8), t.far, c.stripes ?? t.low, c.belly ?? t.top, c.inner, c.line ?? t.line, '#ffffff', c.nose, '#ef8b95'];
};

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

  draw(r: Readonly<Rig>, sway: number, gazeX: number, f: PixelFrame): PixelFrame {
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
    if (wrapped) this.chain(r, a.tail, PART.tailFront);
    this.head(r, gazeX);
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

  private head(r: Readonly<Rig>, gazeX: number): void {
    const cx = this.col(r, r.headX, r.headY);
    const cy = this.row(r, r.headX, r.headY);
    const lean = (r.headRot + r.rot) * RAD;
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
    for (const x of [-2, 0, 2]) {
      this.set(fx + x - Math.round(yaw), Math.round(cy - h), INK.stripe, p);
      this.set(fx + x - Math.round(yaw), Math.round(cy - h) + 1, INK.stripe, p);
    }
    for (let x = -2; x <= 2; x++) for (let y = 2; y <= 3; y++) this.set(fx + x, fy + y, INK.belly, p);
    this.set(fx, fy + 2, INK.nose, p);
    this.set(fx - 1, fy + 3, INK.dark, p);
    this.set(fx + 1, fy + 3, INK.dark, p);
    if (r.mouth > 0.2 || r.tongue > 0.3) this.set(fx, fy + 4, INK.tongue, p);
    this.eye(fx - 3, fy, r);
    this.eye(fx + 3, fy, r);
    if (r.blush > 0.4) {
      this.set(fx - 5, fy + 2, INK.nose, p);
      this.set(fx + 5, fy + 2, INK.nose, p);
    }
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
    const baseX = cx + side * 3.7;
    const baseY = cy - 2.6;
    const turn = lean + side * (0.25 + flat * 0.5);
    for (let row = Math.floor(baseY - 6); row <= baseY + 1; row++) {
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
      } else if (around > own && own >= PART.body && own !== PART.ear && ink[i] !== INK.inner) ink[i] = around === PART.tailFront ? INK.far : ink[i] === INK.fur ? INK.low : ink[i]!;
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
