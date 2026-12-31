import { clamp, gust, smoothstep } from '../math';
import { noise } from '../noise';
import { sprite, tinted, type Sprite } from '../sprites';
import type { ParticleSystem, Stage } from '../stage';
import type { Rgb } from '../../glass/color';

const TILE_W = 512;
const TILE_H = 160;

/** A bank of fog that repeats horizontally, dense at the bottom and torn at the top. */
function bank(color: Rgb, seed: number): Sprite {
  return sprite(TILE_W, TILE_H, (ctx, w, h) => {
    const image = ctx.createImageData(w, h);
    for (let y = 0; y < h; y++) {
      const height = 1 - y / h;
      for (let x = 0; x < w; x++) {
        let sum = 0;
        for (let octave = 0, cells = 4, gain = 0.52; octave < 5; octave++, cells *= 2, gain *= 0.52) {
          sum += gain * noise((x / w) * cells, (y / h) * cells * 0.62, cells, seed + octave);
        }
        const density = smoothstep(0.16 + height * 0.5, 0.62 + height * 0.5, sum) * smoothstep(0, 0.2, 1 - height);
        const i = (y * w + x) * 4;
        image.data[i] = color[0];
        image.data[i + 1] = color[1];
        image.data[i + 2] = color[2];
        image.data[i + 3] = clamp(density * 255, 0, 255);
      }
    }
    ctx.putImageData(image, 0, 0);
  });
}

interface Layer { image: Sprite; pattern: CanvasPattern | null; height: number; tile: number; speed: number; alpha: number; offset: number }

/** Three banks at different speeds. They stay in the lower part, where fewer texts are read. */
export class Fog implements ParticleSystem {
  readonly fps = 30;
  readonly maxScale = 0.5;
  readonly #layers: Layer[];
  #strength = 0;
  #wind = 0;

  constructor(color: string) {
    const light = tinted('#cdd6e2', color, 0.1);
    const shade = tinted('#a9b5c6', color, 0.14);
    this.#layers = [
      { image: bank(shade, 11), pattern: null, height: 0.62, tile: 1500, speed: 7, alpha: 0.22, offset: 0 },
      { image: bank(light, 47), pattern: null, height: 0.44, tile: 1150, speed: 13, alpha: 0.24, offset: 420 },
      { image: bank(light, 83), pattern: null, height: 0.26, tile: 860, speed: 21, alpha: 0.22, offset: 130 },
    ];
  }

  tune(_stage: Stage, intensity: number, wind: number): void {
    this.#strength = clamp(intensity, 0, 1) ** 0.8;
    // Fog without any drift looks like a stain on the screen.
    this.#wind = Math.abs(wind) < 0.12 ? (wind < 0 ? -0.12 : 0.12) : wind;
  }

  frame(stage: Stage, dt: number, time: number): number {
    const { ctx, px, w, h } = stage;
    const wind = gust(this.#wind, time);
    for (const layer of this.#layers) {
      layer.offset = (layer.offset + wind * layer.speed * 4 * dt + layer.tile) % layer.tile;
      const height = h * layer.height * (0.94 + 0.06 * Math.sin(time * 0.11 + layer.speed));
      ctx.globalAlpha = layer.alpha * this.#strength;
      // A pattern repeats without the seams that pictures side by side would show.
      layer.pattern ??= ctx.createPattern(layer.image, 'repeat-x');
      if (!layer.pattern) continue;
      const sx = layer.tile / TILE_W;
      const sy = height / TILE_H;
      ctx.setTransform(sx * px, 0, 0, sy * px, layer.offset * px, (h - height) * px);
      ctx.fillStyle = layer.pattern;
      ctx.fillRect(-layer.offset / sx, 0, w / sx, TILE_H);
    }
    return 0;
  }
}
