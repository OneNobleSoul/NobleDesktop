import { rgba, WHITE, type Rgb } from '../../glass/color';
import { gust, particleCount, pick, random, TAU } from '../math';
import { Pool } from '../pool';
import { spot, sprite, type Sprite } from '../sprites';
import { place, resetTransform, stamp, type ParticleSystem, type Stage } from '../stage';

/** Cool rim, so that flakes stay visible in front of white windows. */
const RIM: Rgb = [128, 152, 190];
const CRYSTALS = 3;

/** Six mirrored arms. `twigs` are [distance from the centre, length] in parts of the radius. */
function crystal(twigs: readonly (readonly [number, number])[]): Sprite {
  return sprite(48, 48, (ctx, w) => {
    const r = w / 2 - 4;
    ctx.translate(w / 2, w / 2);
    ctx.lineCap = 'round';
    for (const [width, style] of [[4.5, rgba(RIM, 0.35)], [2.1, rgba(WHITE, 0.98)]] as const) {
      ctx.lineWidth = width;
      ctx.strokeStyle = style;
      ctx.beginPath();
      for (let arm = 0; arm < 6; arm++) {
        const a = (arm / 6) * TAU;
        const ax = Math.cos(a);
        const ay = Math.sin(a);
        ctx.moveTo(0, 0);
        ctx.lineTo(ax * r, ay * r);
        for (const [at, length] of twigs) {
          for (const side of [-1, 1]) {
            const b = a + side * 0.95;
            ctx.moveTo(ax * r * at, ay * r * at);
            ctx.lineTo(ax * r * at + Math.cos(b) * r * length, ay * r * at + Math.sin(b) * r * length);
          }
        }
      }
      ctx.stroke();
    }
  });
}

/** `size` is the depth, 1 is close. Close flakes are larger, faster and slightly out of focus. */
export class Snow implements ParticleSystem {
  readonly fps = 40;
  readonly maxScale = 1.5;
  readonly #flakes = new Pool(800);
  readonly #soft = spot(32, [[0, 1, WHITE], [0.42, 0.95, WHITE], [0.62, 0.45, RIM], [1, 0, RIM]]);
  readonly #near = spot(64, [[0, 0.8, WHITE], [0.4, 0.55, WHITE], [0.75, 0.16, RIM], [1, 0, RIM]]);
  readonly #crystals = [
    crystal([[0.45, 0.32], [0.7, 0.24]]),
    crystal([[0.6, 0.4]]),
    crystal([[0.32, 0.22], [0.55, 0.32], [0.78, 0.18]]),
  ];
  #target = 0;
  #wind = 0;

  tune(stage: Stage, intensity: number, wind: number): void {
    this.#wind = wind;
    this.#target = particleCount(260, intensity, stage.w, stage.h, this.#flakes.capacity);
    while (this.#flakes.count < this.#target) this.#spawn(this.#flakes.add(), random(0, stage.w), random(-20, stage.h));
  }

  #spawn(i: number, x: number, y: number): void {
    const f = this.#flakes;
    const depth = Math.random() ** 2.4;
    f.x[i] = x;
    f.y[i] = y;
    f.size[i] = depth;
    f.vy[i] = 20 + depth * 62 + random(-5, 9);
    f.phase[i] = random(0, TAU);
    f.life[i] = random(0.35, 0.9);
    f.angle[i] = random(0, TAU);
    f.spin[i] = random(-0.5, 0.5);
    // 0 soft spot, 1 out of focus, 2 and up a crystal
    f.look[i] = depth > 0.82 ? 1 : depth > 0.22 && Math.random() < 0.4 ? 2 + pick(CRYSTALS) : 0;
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx, w, h } = stage;
    const f = this.#flakes;
    const wind = gust(this.#wind, time);
    for (let i = f.count - 1; i >= 0; i--) {
      const depth = f.size[i]!;
      const sway = Math.sin(time * f.life[i]! + f.phase[i]!);
      f.x[i]! += (wind * (30 + depth * 95) + sway * (7 + depth * 15)) * dt;
      f.y[i]! += f.vy[i]! * dt;
      f.angle[i]! += f.spin[i]! * dt;
      if (f.y[i]! > h + 20) {
        if (f.count > this.#target) {
          f.remove(i);
          continue;
        }
        this.#spawn(i, random(0, w), -20);
      }
      if (f.x[i]! < -24) f.x[i] = w + 20;
      else if (f.x[i]! > w + 24) f.x[i] = -20;

      const look = f.look[i]!;
      const x = f.x[i]!;
      const y = f.y[i]!;
      if (look >= 2) {
        ctx.globalAlpha = 0.8;
        const size = 7 + depth * 9;
        stamp(stage, this.#crystals[look - 2]!, x, y, size, size, f.angle[i]!, 0.75 + 0.25 * sway);
        resetTransform(stage);
      } else if (look === 1) {
        ctx.globalAlpha = 0.5;
        place(stage, this.#near, x, y, 9 + depth * 9, 9 + depth * 9);
      } else {
        ctx.globalAlpha = 0.45 + depth * 0.5;
        place(stage, this.#soft, x, y, 3.2 + depth * 7, 3.2 + depth * 7);
      }
    }
    return 0;
  }
}
