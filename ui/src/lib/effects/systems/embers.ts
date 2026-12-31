import { toRgb } from '../../glass/color';
import { envelope, gust, particleCount, random, TAU } from '../math';
import { Pool } from '../pool';
import { spot, type Sprite } from '../sprites';
import { place, type ParticleSystem, type Stage } from '../stage';

function ember(core: string, glow: string): Sprite {
  const c = toRgb(core);
  const g = toRgb(glow);
  return spot(64, [[0, 1, c], [0.1, 0.95, c], [0.17, 0.42, g], [0.45, 0.1, g], [1, 0, g]]);
}

/** Sparks that rise from below, dance in the heat and cool down from yellow to red. */
export class Embers implements ParticleSystem {
  readonly fps = 60;
  readonly maxScale = 1.5;
  readonly #sparks = new Pool(260);
  readonly #heat = [ember('#fff1c4', '#ffb347'), ember('#ffc266', '#ff7a2a'), ember('#ff7b3a', '#e23a1c')];
  #target = 0;
  #wind = 0;

  tune(stage: Stage, intensity: number, wind: number): void {
    this.#wind = wind;
    this.#target = particleCount(80, intensity, stage.w, stage.h, this.#sparks.capacity);
    while (this.#sparks.count < this.#target) {
      const i = this.#sparks.add();
      this.#spawn(i, stage);
      const t = Math.random();
      this.#sparks.age[i] = t * this.#sparks.life[i]!;
      this.#sparks.y[i]! += this.#sparks.vy[i]! * this.#sparks.age[i]!;
    }
  }

  #spawn(i: number, stage: Stage): void {
    const s = this.#sparks;
    s.x[i] = random(-0.05, 1.05) * stage.w;
    s.y[i] = stage.h + random(4, 30);
    s.vy[i] = -random(38, 118);
    s.size[i] = random(1.5, 4);
    s.phase[i] = random(0, TAU);
    s.spin[i] = random(7, 17);
    s.age[i] = 0;
    s.life[i] = random(3.5, 8.5);
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx } = stage;
    const s = this.#sparks;
    const wind = gust(this.#wind, time) * 70;
    for (let i = s.count - 1; i >= 0; i--) {
      const t = (s.age[i]! += dt) / s.life[i]!;
      if (t >= 1) {
        if (s.count > this.#target) {
          s.remove(i);
          continue;
        }
        this.#spawn(i, stage);
        continue;
      }
      const phase = s.phase[i]!;
      const heat = Math.sin(time * 1.4 + phase) * 24 + Math.sin(time * 3.1 + phase * 2.3 + s.y[i]! * 0.012) * 18;
      s.x[i]! += (wind + heat) * dt;
      s.y[i]! += s.vy[i]! * (1 - 0.45 * t) * dt;
      const flicker = 0.74 + 0.26 * Math.sin(time * s.spin[i]! + phase);
      const size = s.size[i]! * (1 - 0.45 * t) * 7;
      ctx.globalAlpha = envelope(t, 0.06, 0.45) * flicker * 0.92;
      place(stage, this.#heat[t < 0.28 ? 0 : t < 0.62 ? 1 : 2]!, s.x[i]!, s.y[i]!, size, size);
    }
    return 0;
  }
}
