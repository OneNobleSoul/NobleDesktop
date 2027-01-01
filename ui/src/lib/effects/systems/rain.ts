import { rgba } from '../../glass/color';
import { clamp, gust, particleCount, pick, random } from '../math';
import { Pool } from '../pool';
import { spot, sprite, tinted, type Sprite } from '../sprites';
import { place, resetTransform, stamp, type ParticleSystem, type Stage } from '../stage';

const RING_LIFE = 0.42;
/** Only drops in the front reach the ground visibly. */
const SPLASH_DEPTH = 0.45;

/** Drops in depth, splashes at the lower edge. `size` is the depth, 1 is close. */
export class Rain implements ParticleSystem {
  readonly fps = 60;
  readonly maxScale = 1.5;
  readonly #drops = new Pool(900);
  readonly #rings = new Pool(120);
  readonly #spray = new Pool(260);
  readonly #streak: Sprite;
  readonly #ring: Sprite;
  readonly #dot: Sprite;
  #target = 0;
  #wind = 0;

  constructor(color: string) {
    const water = tinted('#a4bcdb', color, 0.14);
    this.#streak = sprite(4, 72, (ctx, w, h) => {
      const g = ctx.createLinearGradient(0, 0, 0, h);
      g.addColorStop(0, rgba(water, 0));
      g.addColorStop(0.75, rgba(water, 0.7));
      g.addColorStop(1, rgba(water, 1));
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.moveTo(w / 2, 0);
      ctx.lineTo(w, h - 2);
      ctx.quadraticCurveTo(w / 2, h + 2, 0, h - 2);
      ctx.fill();
    });
    this.#ring = sprite(48, 18, (ctx, w, h) => {
      ctx.strokeStyle = rgba(water, 0.9);
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.ellipse(w / 2, h / 2, w / 2 - 2, h / 2 - 2, 0, 0, 7);
      ctx.stroke();
    });
    this.#dot = spot(8, [[0, 1, water], [0.5, 0.9, water], [1, 0, water]]);
  }

  tune(stage: Stage, intensity: number, wind: number): void {
    this.#wind = wind;
    this.#target = particleCount(330, intensity, stage.w, stage.h, this.#drops.capacity);
    while (this.#drops.count < this.#target) this.#spawn(this.#drops.add(), stage, random(-stage.h, stage.h));
  }

  #spawn(i: number, stage: Stage, y: number): void {
    const d = this.#drops;
    const depth = 0.25 + 0.75 * Math.random() ** 1.6;
    const drift = this.#wind * 0.42 * stage.h;
    d.size[i] = depth;
    d.vy[i] = 620 + depth * 760;
    d.x[i] = random(Math.min(0, -drift), stage.w + Math.max(0, -drift));
    d.y[i] = y;
    // Ground line of this drop. A band instead of a line gives the ground some depth.
    d.life[i] = stage.h - 2 - (1 - depth) * 26 * Math.random();
  }

  #splash(x: number, y: number, depth: number): void {
    const ring = this.#rings.add();
    if (ring >= 0) {
      this.#rings.x[ring] = x;
      this.#rings.y[ring] = y;
      this.#rings.size[ring] = depth;
      this.#rings.age[ring] = 0;
    }
    for (let n = 1 + pick(3); n > 0; n--) {
      const s = this.#spray.add();
      if (s < 0) return;
      this.#spray.x[s] = x;
      this.#spray.y[s] = y;
      this.#spray.vx[s] = random(-46, 46) + this.#wind * 40;
      this.#spray.vy[s] = -random(50, 130) * depth;
      this.#spray.size[s] = random(1.2, 2.4) * depth;
      this.#spray.life[s] = y;
    }
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx } = stage;
    const d = this.#drops;
    const slope = gust(this.#wind, time) * 0.42;
    const angle = -Math.atan(slope);
    for (let i = d.count - 1; i >= 0; i--) {
      const depth = d.size[i]!;
      const step = d.vy[i]! * dt;
      d.y[i]! += step;
      d.x[i]! += step * slope;
      if (d.y[i]! >= d.life[i]!) {
        if (depth > SPLASH_DEPTH) this.#splash(d.x[i]!, d.life[i]!, depth);
        if (d.count > this.#target) {
          d.remove(i);
          continue;
        }
        this.#spawn(i, stage, random(-160, -20));
      }
      ctx.globalAlpha = 0.14 + depth * 0.36;
      stamp(stage, this.#streak, d.x[i]!, d.y[i]! - 14 * depth, 1 + depth * 1.1, 14 + depth * 30, angle);
    }
    resetTransform(stage);
    this.#drawSplashes(stage, dt);
    return 0;
  }

  #drawSplashes(stage: Stage, dt: number): void {
    const { ctx } = stage;
    const r = this.#rings;
    for (let i = r.count - 1; i >= 0; i--) {
      const t = (r.age[i]! += dt) / RING_LIFE;
      if (t >= 1) {
        r.remove(i);
        continue;
      }
      const w = (5 + 22 * Math.sqrt(t)) * r.size[i]!;
      ctx.globalAlpha = 0.6 * (1 - t) * r.size[i]!;
      place(stage, this.#ring, r.x[i]!, r.y[i]!, w, w * 0.36);
    }
    const s = this.#spray;
    ctx.globalAlpha = 0.65;
    for (let i = s.count - 1; i >= 0; i--) {
      s.vy[i]! += 620 * dt;
      s.x[i]! += s.vx[i]! * dt;
      s.y[i]! += s.vy[i]! * dt;
      if (s.y[i]! > s.life[i]!) s.remove(i);
      else place(stage, this.#dot, s.x[i]!, s.y[i]!, s.size[i]!, clamp(s.size[i]! * 1.2, 1, 4));
    }
  }
}
