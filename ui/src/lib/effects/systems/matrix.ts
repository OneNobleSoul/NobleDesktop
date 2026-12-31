import { mixRgb, rgba, toRgb, WHITE, type Rgb } from '../../glass/color';
import { clamp, pick, random } from '../math';
import { Pool } from '../pool';
import { sprite, type Sprite } from '../sprites';
import type { ParticleSystem, Stage } from '../stage';

const GLYPHS = '0123456789ABCDEF<>/{}[]#$%&*+=;:|~^';
const CELL_W = 15;
const CELL_H = 19;
/** The atlas is drawn larger than on screen, for sharp glyphs on dense displays. */
const ATLAS_SCALE = 2;

/** Columns of code. `y` is the row of the head, `size` the length of the tail in rows. */
export class Matrix implements ParticleSystem {
  readonly fps = 16;
  readonly maxScale = 2;
  readonly #columns = new Pool(160);
  readonly #tail: Sprite;
  readonly #head: Sprite;
  /** Glyph per cell of the screen. A few change with every frame. */
  #cells = new Uint8Array(0);
  #cols = 0;
  #rows = 0;
  #target = 0;

  constructor(color: string) {
    const base = toRgb(color);
    this.#tail = this.#atlas(base);
    this.#head = this.#atlas(mixRgb(base, WHITE, 0.65));
    const font = "600 14px 'JetBrains Mono Variable'";
    // The first call may come before the font is there. Draw the atlas again when it has loaded.
    if (!document.fonts?.check(font)) {
      void document.fonts?.load(font, GLYPHS).then(() => {
        this.#paint(this.#tail, base);
        this.#paint(this.#head, mixRgb(base, WHITE, 0.65));
      });
    }
  }

  #atlas(color: Rgb): Sprite {
    const canvas = sprite(GLYPHS.length * CELL_W * ATLAS_SCALE, CELL_H * ATLAS_SCALE, () => undefined);
    this.#paint(canvas, color);
    return canvas;
  }

  #paint(canvas: Sprite, color: Rgb): void {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.fillStyle = rgba(color, 1);
    ctx.font = `600 ${14 * ATLAS_SCALE}px 'JetBrains Mono Variable', Consolas, monospace`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    [...GLYPHS].forEach((glyph, i) => ctx.fillText(glyph, (i + 0.5) * CELL_W * ATLAS_SCALE, (CELL_H / 2) * ATLAS_SCALE));
  }

  tune(stage: Stage, intensity: number): void {
    this.#cols = Math.ceil(stage.w / CELL_W);
    this.#rows = Math.ceil(stage.h / CELL_H);
    if (this.#cells.length !== this.#cols * this.#rows) {
      this.#cells = new Uint8Array(this.#cols * this.#rows).map(() => pick(GLYPHS.length));
    }
    this.#target = clamp(Math.round(this.#cols * 0.62 * intensity), intensity > 0 ? 1 : 0, this.#columns.capacity);
    while (this.#columns.count < this.#target) this.#spawn(this.#columns.add(), random(-this.#rows * 0.6, this.#rows));
  }

  #spawn(i: number, y: number): void {
    const c = this.#columns;
    c.x[i] = pick(this.#cols);
    c.y[i] = y;
    c.vy[i] = random(5, 15);
    c.size[i] = random(7, 22);
    c.life[i] = random(0.3, 0.75);
  }

  frame(stage: Stage, dt: number): number {
    const { ctx } = stage;
    const c = this.#columns;
    for (let n = 0; n < 12; n++) this.#cells[pick(this.#cells.length)] = pick(GLYPHS.length);
    for (let i = c.count - 1; i >= 0; i--) {
      c.y[i]! += c.vy[i]! * dt;
      const head = Math.floor(c.y[i]!);
      const length = c.size[i]!;
      if (head - length > this.#rows) {
        if (c.count > this.#target) c.remove(i);
        else this.#spawn(i, random(-14, 0));
        continue;
      }
      const col = c.x[i]!;
      for (let k = 0; k < length; k++) {
        const row = head - k;
        if (row < 0 || row >= this.#rows) continue;
        const fade = 1 - k / length;
        ctx.globalAlpha = k === 0 ? 0.85 * c.life[i]! + 0.1 : 0.62 * c.life[i]! * fade * fade;
        const glyph = this.#cells[row * this.#cols + col]!;
        ctx.drawImage(
          k === 0 ? this.#head : this.#tail,
          glyph * CELL_W * ATLAS_SCALE, 0, CELL_W * ATLAS_SCALE, CELL_H * ATLAS_SCALE,
          col * CELL_W, row * CELL_H, CELL_W, CELL_H,
        );
      }
    }
    return 0;
  }
}
