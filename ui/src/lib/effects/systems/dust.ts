import { rgba, WHITE } from '../../glass/color';
import { gust, particleCount, random, smoothstep, TAU } from '../math';
import { Pool } from '../pool';
import { spot, sprite, tinted, type Sprite } from '../sprites';
import { place, type ParticleSystem, type Stage } from '../stage';

/** Slope of the light shafts: x moves this many px per px down. */
const LEAN = -0.62;
/** Shafts as [start at the top edge as part of the width, width in parts of the width, strength]. */
const SHAFTS = [[0.62, 0.13, 1], [0.86, 0.08, 0.7], [1.12, 0.16, 0.85]] as const;

/** How much light reaches a point, 0..1. */
export function lightAt(x: number, y: number, w: number): number {
  const top = (x - LEAN * y) / w;
  let light = 0;
  for (const [start, width, strength] of SHAFTS) {
    const off = Math.abs(top - start - width / 2) / (width / 2);
    light = Math.max(light, strength * (1 - smoothstep(0.45, 1.15, off)));
  }
  return light;
}

/** Motes that only show up where a shaft of light falls. */
export class Dust implements ParticleSystem {
  readonly fps = 30;
  readonly maxScale = 1;
  readonly #motes = new Pool(600);
  readonly #mote: Sprite;
  readonly #shaft: Sprite;
  #target = 0;
  #wind = 0;
  #strength = 0;

  constructor(color: string) {
    const sun = tinted('#ffe3b0', color, 0.18);
    // The amber halo is a glow on dark ground and an outline on light ground.
    const amber = tinted('#b8742a', color, 0.25);
    this.#mote = spot(24, [[0, 1, sun], [0.12, 0.9, sun], [0.42, 0.55, amber], [1, 0, amber]]);
    this.#shaft = sprite(64, 128, (ctx, w, h) => {
      const across = ctx.createLinearGradient(0, 0, w, 0);
      across.addColorStop(0, rgba(sun, 0));
      across.addColorStop(0.3, rgba(sun, 0.9));
      across.addColorStop(0.7, rgba(sun, 1));
      across.addColorStop(1, rgba(sun, 0));
      ctx.fillStyle = across;
      ctx.fillRect(0, 0, w, h);
      ctx.globalCompositeOperation = 'destination-in';
      const down = ctx.createLinearGradient(0, 0, 0, h);
      down.addColorStop(0, rgba(WHITE, 1));
      down.addColorStop(0.55, rgba(WHITE, 0.45));
      down.addColorStop(1, rgba(WHITE, 0));
      ctx.fillStyle = down;
      ctx.fillRect(0, 0, w, h);
    });
  }

  tune(stage: Stage, intensity: number, wind: number): void {
    this.#wind = wind;
    this.#strength = Math.sqrt(Math.max(0, intensity));
    this.#target = particleCount(230, intensity, stage.w, stage.h, this.#motes.capacity);
    const m = this.#motes;
    m.count = Math.min(m.count, this.#target);
    while (m.count < this.#target) {
      const i = m.add();
      m.x[i] = random(0, stage.w);
      m.y[i] = random(0, stage.h);
      m.vx[i] = random(-6, 6);
      m.vy[i] = random(-5, 7);
      m.size[i] = 3 + 6 * Math.random() ** 2.5;
      m.phase[i] = random(0, TAU);
      m.spin[i] = random(0.4, 1.5);
    }
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx, px, w, h } = stage;
    // The shafts breathe slowly, as if clouds passed by.
    for (let n = 0; n < SHAFTS.length; n++) {
      const [start, width, strength] = SHAFTS[n]!;
      ctx.setTransform(px, 0, LEAN * px, px, 0, 0);
      ctx.globalAlpha = 0.16 * strength * this.#strength * (0.8 + 0.2 * Math.sin(time * 0.16 + n * 2.1));
      ctx.drawImage(this.#shaft, start * w, 0, width * w, h);
    }
    ctx.setTransform(px, 0, 0, px, 0, 0);

    const m = this.#motes;
    const wind = gust(this.#wind, time) * 16;
    for (let i = 0; i < m.count; i++) {
      const phase = m.phase[i]!;
      m.x[i]! += (m.vx[i]! + wind + Math.sin(time * 0.35 + phase) * 5) * dt;
      m.y[i]! += (m.vy[i]! + Math.cos(time * 0.28 + phase * 1.7) * 5) * dt;
      if (m.x[i]! < -8) m.x[i] = w + 6;
      else if (m.x[i]! > w + 8) m.x[i] = -6;
      if (m.y[i]! < -8) m.y[i] = h + 6;
      else if (m.y[i]! > h + 8) m.y[i] = -6;
      const light = lightAt(m.x[i]!, m.y[i]!, w) * (1 - 0.7 * (m.y[i]! / h));
      if (light < 0.03) continue;
      const twinkle = 0.62 + 0.38 * Math.sin(time * m.spin[i]! + phase);
      ctx.globalAlpha = Math.min(1, light * twinkle * 1.3);
      place(stage, this.#mote, m.x[i]!, m.y[i]!, m.size[i]!, m.size[i]!);
    }
    return 0;
  }
}
