import { mixRgb, rgba, toRgb, WHITE } from '../../glass/color';
import { clamp, envelope, random } from '../math';
import { Pool } from '../pool';
import { spot, sprite, type Sprite } from '../sprites';
import { place, resetTransform, stamp, type ParticleSystem, type Stage } from '../stage';

/** One star at a time, now and then two or three. In between the frame loop sleeps. */
export class ShootingStars implements ParticleSystem {
  readonly fps = 60;
  readonly maxScale = 2;
  readonly #stars = new Pool(4);
  readonly #glitter = new Pool(80);
  readonly #trail: Sprite;
  readonly #head: Sprite;
  readonly #speck: Sprite;
  #intensity = 0;
  #wind = 0;
  /** Clock time of the next star. The first one comes quickly, so a preview shows something. */
  #next = performance.now() + 250;

  constructor(color: string) {
    const glow = mixRgb(toRgb('#bcd3ff'), toRgb(color), 0.4);
    this.#trail = sprite(256, 8, (ctx, w, h) => {
      const g = ctx.createLinearGradient(0, 0, w, 0);
      g.addColorStop(0, rgba(glow, 0));
      g.addColorStop(0.6, rgba(glow, 0.34));
      g.addColorStop(1, rgba(mixRgb(glow, WHITE, 0.7), 1));
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.moveTo(0, h / 2);
      ctx.lineTo(w - 3, 0.5);
      ctx.quadraticCurveTo(w + 2, h / 2, w - 3, h - 0.5);
      ctx.fill();
    });
    this.#head = spot(64, [[0, 1, WHITE], [0.1, 0.9, WHITE], [0.2, 0.32, glow], [0.5, 0.08, glow], [1, 0, glow]]);
    this.#speck = spot(16, [[0, 1, mixRgb(glow, WHITE, 0.6)], [0.4, 0.6, glow], [1, 0, glow]]);
  }

  tune(_stage: Stage, intensity: number, wind: number): void {
    this.#intensity = clamp(intensity, 0, 1);
    this.#wind = wind;
  }

  #launch(stage: Stage): void {
    const s = this.#stars;
    const i = s.add();
    if (i < 0) return;
    // Wind decides the side, so a look can let them all fall the same way.
    const left = this.#wind === 0 ? Math.random() < 0.5 : this.#wind < 0;
    const angle = random(0.3, 0.62);
    const speed = random(0.5, 0.85) * Math.max(stage.w, 900);
    s.x[i] = stage.w * (left ? random(0.4, 1.02) : random(-0.02, 0.6));
    s.y[i] = stage.h * random(-0.04, 0.34);
    s.angle[i] = left ? Math.PI - angle : angle;
    s.vx[i] = Math.cos(s.angle[i]!) * speed;
    s.vy[i] = Math.sin(s.angle[i]!) * speed;
    s.size[i] = random(0.7, 1.15);
    s.age[i] = 0;
    s.life[i] = random(0.75, 1.35);
  }

  /** 3 to 40 seconds, shorter with more intensity. */
  #pause(): number {
    return (3000 + 26000 * (1 - this.#intensity) ** 1.6) * random(0.55, 1.35);
  }

  frame(stage: Stage, dt: number): number {
    const now = performance.now();
    if (now >= this.#next) {
      this.#launch(stage);
      this.#next = now + (Math.random() < 0.16 ? random(180, 700) : this.#pause());
    }
    this.#drawGlitter(stage, dt);
    this.#drawStars(stage, dt);
    if (this.#stars.count + this.#glitter.count > 0) return 0;
    return Math.max(16, this.#next - now);
  }

  #drawStars(stage: Stage, dt: number): void {
    const { ctx } = stage;
    const s = this.#stars;
    for (let i = s.count - 1; i >= 0; i--) {
      const t = (s.age[i]! += dt) / s.life[i]!;
      if (t >= 1) {
        s.remove(i);
        continue;
      }
      s.x[i]! += s.vx[i]! * dt;
      s.y[i]! += s.vy[i]! * dt;
      const x = s.x[i]!;
      const y = s.y[i]!;
      const light = envelope(t, 0.18, 0.55);
      const length = 250 * s.size[i]! * Math.min(1, t * 4) * (1 - 0.5 * t);
      const angle = s.angle[i]!;
      ctx.globalAlpha = light * 0.85;
      stamp(stage, this.#trail, x - (Math.cos(angle) * length) / 2, y - (Math.sin(angle) * length) / 2, length, 2.6 * s.size[i]!, angle);
      resetTransform(stage);
      ctx.globalAlpha = light;
      place(stage, this.#head, x, y, 26 * s.size[i]!, 26 * s.size[i]!);
      if (Math.random() < dt * 34) this.#shed(x, y, s.vx[i]!, s.vy[i]!);
    }
  }

  #shed(x: number, y: number, vx: number, vy: number): void {
    const g = this.#glitter;
    const i = g.add();
    if (i < 0) return;
    g.x[i] = x;
    g.y[i] = y;
    g.vx[i] = vx * 0.12 + random(-14, 14);
    g.vy[i] = vy * 0.12 + random(-14, 14);
    g.size[i] = random(1.6, 3.2);
    g.age[i] = 0;
    g.life[i] = random(0.35, 0.95);
  }

  #drawGlitter(stage: Stage, dt: number): void {
    const g = this.#glitter;
    for (let i = g.count - 1; i >= 0; i--) {
      const t = (g.age[i]! += dt) / g.life[i]!;
      if (t >= 1) {
        g.remove(i);
        continue;
      }
      g.vy[i]! += 26 * dt;
      g.x[i]! += g.vx[i]! * dt;
      g.y[i]! += g.vy[i]! * dt;
      stage.ctx.globalAlpha = (1 - t) * 0.75;
      place(stage, this.#speck, g.x[i]!, g.y[i]!, g.size[i]!, g.size[i]!);
    }
  }
}
