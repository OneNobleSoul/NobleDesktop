import { mixRgb, WHITE } from '../../glass/color';
import { blink, gust, particleCount, random, TAU } from '../math';
import { Pool } from '../pool';
import { spot, tinted, type Sprite } from '../sprites';
import { place, type ParticleSystem, type Stage } from '../stage';

/** Slow wanderers with their own blink rhythm. `life` is the length of one cycle in seconds. */
export class Fireflies implements ParticleSystem {
  readonly fps = 30;
  readonly maxScale = 1.5;
  readonly #flies = new Pool(120);
  readonly #halo: Sprite;
  readonly #core: Sprite;
  #target = 0;
  #wind = 0;

  constructor(color: string) {
    const glow = tinted('#d4ee5e', color, 0.22);
    this.#halo = spot(128, [[0, 0.62, glow], [0.12, 0.4, glow], [0.35, 0.13, glow], [0.7, 0.03, glow], [1, 0, glow]]);
    this.#core = spot(24, [[0, 1, mixRgb(glow, WHITE, 0.75)], [0.4, 0.95, mixRgb(glow, WHITE, 0.3)], [1, 0, glow]]);
  }

  tune(stage: Stage, intensity: number, wind: number): void {
    this.#wind = wind;
    this.#target = particleCount(44, intensity, stage.w, stage.h, this.#flies.capacity);
    while (this.#flies.count < this.#target) this.#spawn(this.#flies.add(), stage);
  }

  #spawn(i: number, stage: Stage): void {
    const f = this.#flies;
    f.x[i] = random(0, stage.w);
    f.y[i] = stage.h * (0.18 + 0.82 * Math.sqrt(Math.random()));
    f.angle[i] = random(0, TAU);
    f.spin[i] = 0;
    f.vx[i] = random(9, 26);
    f.size[i] = random(0.65, 1.25);
    f.life[i] = random(2.8, 6.5);
    f.age[i] = random(0, f.life[i]!);
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx, w, h } = stage;
    const f = this.#flies;
    const wind = gust(this.#wind, time) * 10;
    for (let i = f.count - 1; i >= 0; i--) {
      const cycle = (f.age[i]! += dt) / f.life[i]!;
      if (cycle >= 1) {
        f.age[i] = 0;
        if (f.count > this.#target) {
          f.remove(i);
          continue;
        }
      }
      f.spin[i] = f.spin[i]! * (1 - 0.9 * dt) + random(-2.6, 2.6) * dt;
      f.angle[i]! += f.spin[i]! * dt * 2;
      // They speed up a little while they glow, like the real ones on their short arcs.
      const light = blink(cycle);
      const speed = f.vx[i]! * (0.7 + light * 0.8);
      f.x[i]! += (Math.cos(f.angle[i]!) * speed + wind) * dt;
      f.y[i]! += Math.sin(f.angle[i]!) * speed * 0.7 * dt;
      if (f.x[i]! < -40) f.x[i] = w + 30;
      else if (f.x[i]! > w + 40) f.x[i] = -30;
      if (f.y[i]! < h * 0.08) f.angle[i] = random(0.4, 2.7);
      else if (f.y[i]! > h) f.angle[i] = -random(0.4, 2.7);

      if (light < 0.01) continue;
      const size = f.size[i]!;
      ctx.globalAlpha = light * 0.8;
      place(stage, this.#halo, f.x[i]!, f.y[i]!, 78 * size, 78 * size);
      ctx.globalAlpha = light;
      place(stage, this.#core, f.x[i]!, f.y[i]!, 6.5 * size, 6.5 * size);
    }
    return 0;
  }
}
