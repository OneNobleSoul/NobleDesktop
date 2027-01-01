import { mixRgb, rgba, toRgb, WHITE } from '../../glass/color';
import { envelope, gust, particleCount, pick, random, TAU } from '../math';
import { Pool } from '../pool';
import { sprite, tinted, type Sprite } from '../sprites';
import { place, resetTransform, stamp, type ParticleSystem, type Stage } from '../stage';

const FILM = ['#9fd8ff', '#c9a7ff', '#ffb3d9', '#ffe6a3', '#a8f0d0', '#9fd8ff'];
const POP_SECONDS = 0.34;

/** Thin film with a coloured rim, a window reflection and an almost empty middle. */
function bubble(color: string, turn: number): Sprite {
  return sprite(144, 144, (ctx, w) => {
    const r = w / 2;
    const film = ctx.createConicGradient(turn, r, r);
    FILM.forEach((hex, i) => film.addColorStop(i / (FILM.length - 1), rgba(tinted(hex, color, 0.2), 1)));
    ctx.fillStyle = film;
    ctx.beginPath();
    ctx.arc(r, r, r - 2, 0, TAU);
    ctx.fill();
    // Keep the film near the rim, thin it out towards the centre.
    ctx.globalCompositeOperation = 'destination-in';
    const mask = ctx.createRadialGradient(r, r, 0, r, r, r - 2);
    for (const [at, alpha] of [[0, 0.03], [0.62, 0.07], [0.86, 0.26], [0.95, 0.72], [0.985, 0.85], [1, 0]] as const) mask.addColorStop(at, rgba(WHITE, alpha));
    ctx.fillStyle = mask;
    ctx.fillRect(0, 0, w, w);
    ctx.globalCompositeOperation = 'source-over';
    ctx.lineCap = 'round';
    ctx.strokeStyle = rgba(WHITE, 0.85);
    ctx.lineWidth = 5;
    ctx.beginPath();
    ctx.arc(r, r, r * 0.74, -2.5, -1.9);
    ctx.stroke();
    ctx.strokeStyle = rgba(WHITE, 0.4);
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.arc(r, r, r * 0.76, 0.5, 1);
    ctx.stroke();
  });
}

export class Bubbles implements ParticleSystem {
  readonly fps = 40;
  readonly maxScale = 1.5;
  readonly #bubbles = new Pool(60);
  readonly #pops = new Pool(20);
  readonly #films: Sprite[];
  readonly #burst: Sprite;
  #target = 0;
  #wind = 0;

  constructor(color: string) {
    this.#films = [0.4, 2.3, 4.1].map((turn) => bubble(color, turn));
    const drop = mixRgb(toRgb('#a9d4f5'), toRgb(color), 0.2);
    this.#burst = sprite(144, 144, (ctx, w) => {
      ctx.fillStyle = rgba(drop, 0.9);
      for (let n = 0; n < 14; n++) {
        const a = (n / 14) * TAU + (n % 3) * 0.09;
        const r = w * (0.41 + 0.05 * (n % 2));
        ctx.beginPath();
        ctx.arc(w / 2 + Math.cos(a) * r, w / 2 + Math.sin(a) * r, 2 + (n % 3), 0, TAU);
        ctx.fill();
      }
    });
  }

  tune(stage: Stage, intensity: number, wind: number): void {
    this.#wind = wind;
    this.#target = particleCount(22, intensity, stage.w, stage.h, this.#bubbles.capacity);
    while (this.#bubbles.count < this.#target) this.#spawn(this.#bubbles.add(), stage, random(0.1, 1.1) * stage.h);
  }

  #spawn(i: number, stage: Stage, y: number): void {
    const b = this.#bubbles;
    const size = 12 + 42 * Math.random() ** 1.9;
    b.size[i] = size;
    b.x[i] = random(0, stage.w);
    b.y[i] = y;
    b.vy[i] = -random(17, 34) * (1 + 10 / size);
    b.phase[i] = random(0, TAU);
    b.angle[i] = random(-0.4, 0.4);
    b.age[i] = 0;
    b.life[i] = random(9, 30);
    b.look[i] = pick(this.#films.length);
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx, w } = stage;
    const b = this.#bubbles;
    const wind = gust(this.#wind, time) * 34;
    for (let i = b.count - 1; i >= 0; i--) {
      const phase = b.phase[i]!;
      const size = b.size[i]!;
      const t = (b.age[i]! += dt) / b.life[i]!;
      b.x[i]! += (wind + Math.sin(time * 0.8 + phase) * 11) * dt;
      b.y[i]! += b.vy[i]! * dt;
      if (b.x[i]! < -size) b.x[i] = w + size * 0.8;
      else if (b.x[i]! > w + size) b.x[i] = -size * 0.8;
      if (t >= 1 || b.y[i]! < -size) {
        if (t >= 1) this.#pop(b.x[i]!, b.y[i]!, size);
        if (b.count > this.#target) b.remove(i);
        else this.#spawn(i, stage, stage.h + 60);
        continue;
      }
      const wobble = 1 + 0.035 * Math.sin(time * 2.6 + phase);
      ctx.globalAlpha = envelope(t, 0.05, 0.001) * 0.78;
      stamp(stage, this.#films[b.look[i]!]!, b.x[i]!, b.y[i]!, size * wobble, size / wobble, b.angle[i]!);
    }
    resetTransform(stage);
    this.#drawPops(stage, dt);
    return 0;
  }

  #pop(x: number, y: number, size: number): void {
    const i = this.#pops.add();
    if (i < 0) return;
    this.#pops.x[i] = x;
    this.#pops.y[i] = y;
    this.#pops.size[i] = size;
    this.#pops.age[i] = 0;
  }

  #drawPops(stage: Stage, dt: number): void {
    const p = this.#pops;
    for (let i = p.count - 1; i >= 0; i--) {
      const t = (p.age[i]! += dt) / POP_SECONDS;
      if (t >= 1) {
        p.remove(i);
        continue;
      }
      const size = p.size[i]! * (0.95 + 0.55 * Math.sqrt(t));
      stage.ctx.globalAlpha = 0.8 * (1 - t);
      place(stage, this.#burst, p.x[i]!, p.y[i]! + 14 * t * t, size, size);
    }
  }
}
