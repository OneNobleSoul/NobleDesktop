import { gust, particleCount, pick, random, TAU } from '../math';
import { Pool } from '../pool';
import { confettiPapers, leafShapes, petalShapes, type Paper } from '../shapes';
import { resetTransform, stamp, type ParticleSystem, type Stage } from '../stage';

interface FlutterStyle {
  papers: readonly Paper[];
  perMegapixel: number;
  size: readonly [min: number, max: number];
  fall: readonly [min: number, max: number];
  /** Sideways swing in px. */
  swing: number;
  /** Turns around the long axis, in radians per second. */
  tumble: readonly [min: number, max: number];
  /** How far the wind carries it, in px per second at full wind. */
  drift: number;
  alpha: number;
}

/** Flat things that tumble while they fall: petals, leaves and paper. `phase` is the tumble angle. */
class Flutter implements ParticleSystem {
  readonly fps = 60;
  readonly maxScale = 2;
  readonly #pieces = new Pool(220);
  readonly #style: FlutterStyle;
  #target = 0;
  #wind = 0;

  constructor(style: FlutterStyle) {
    this.#style = style;
  }

  tune(stage: Stage, intensity: number, wind: number): void {
    this.#wind = wind;
    this.#target = particleCount(this.#style.perMegapixel, intensity, stage.w, stage.h, this.#pieces.capacity);
    while (this.#pieces.count < this.#target) this.#spawn(this.#pieces.add(), stage, random(-40, stage.h));
  }

  #spawn(i: number, stage: Stage, y: number): void {
    const { size, fall, tumble, papers, drift } = this.#style;
    const p = this.#pieces;
    // Pieces need about half the height to arrive, so start upwind of the screen as well.
    const upwind = -this.#wind * drift * 6;
    p.x[i] = random(Math.min(0, upwind), stage.w + Math.max(0, upwind));
    p.y[i] = y;
    const near = Math.random();
    p.size[i] = size[0] + near * (size[1] - size[0]);
    p.vy[i] = fall[0] + (0.35 * near + 0.65 * Math.random()) * (fall[1] - fall[0]);
    p.life[i] = random(tumble[0], tumble[1]) * (Math.random() < 0.5 ? -1 : 1);
    p.phase[i] = random(0, TAU);
    p.angle[i] = random(0, TAU);
    p.spin[i] = random(-0.7, 0.7);
    p.look[i] = pick(papers.length);
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx, w, h } = stage;
    const { swing, drift, alpha, papers, size } = this.#style;
    const p = this.#pieces;
    const wind = gust(this.#wind, time) * drift;
    for (let i = p.count - 1; i >= 0; i--) {
      const phase = (p.phase[i]! += p.life[i]! * dt);
      const face = Math.cos(phase);
      // Seen flat it catches air and slows down, edge on it slips through.
      p.y[i]! += p.vy[i]! * (1.25 - 0.5 * Math.abs(face)) * dt;
      p.x[i]! += (wind + Math.sin(phase * 0.5) * swing) * dt;
      p.angle[i]! += (p.spin[i]! + Math.sin(phase * 0.5) * 0.5) * dt;
      if (p.y[i]! > h + 30 || p.x[i]! < -w * 0.5 || p.x[i]! > w * 1.5) {
        if (p.count > this.#target) {
          p.remove(i);
          continue;
        }
        this.#spawn(i, stage, -30);
      }
      const paper = papers[p.look[i]!]!;
      const flip = Math.abs(face) < 0.12 ? 0.12 : face;
      const length = p.size[i]!;
      ctx.globalAlpha = alpha * (0.75 + (0.25 * length) / size[1]);
      stamp(stage, face > 0 ? paper.front : paper.back, p.x[i]!, p.y[i]!, length * paper.ratio, length, p.angle[i]!, flip);
    }
    resetTransform(stage);
    return 0;
  }
}

export const sakura = (color: string): ParticleSystem =>
  new Flutter({ papers: petalShapes(color), perMegapixel: 42, size: [9, 17], fall: [26, 58], swing: 34, tumble: [0.9, 2.2], drift: 70, alpha: 0.9 });

export const leaves = (): ParticleSystem =>
  new Flutter({ papers: leafShapes(), perMegapixel: 24, size: [16, 30], fall: [30, 66], swing: 46, tumble: [0.7, 1.7], drift: 90, alpha: 0.88 });

export const confetti = (color: string): ParticleSystem =>
  new Flutter({ papers: confettiPapers(color), perMegapixel: 48, size: [7, 13], fall: [42, 92], swing: 22, tumble: [2.4, 6], drift: 60, alpha: 0.85 });
