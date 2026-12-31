import { mixRgb, rgba, toRgb, type Rgb } from '../glass/color';

export type Sprite = HTMLCanvasElement;

/** Pre-rendered picture. Drawing it is much cheaper than drawing paths in every frame. */
export function sprite(w: number, h: number, draw: (ctx: CanvasRenderingContext2D, w: number, h: number) => void): Sprite {
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  if (ctx) draw(ctx, w, h);
  return canvas;
}

/** Colour of an effect, moved towards the tint of the look. */
export const tinted = (base: string, tint: string, amount: number): Rgb => mixRgb(toRgb(base), toRgb(tint), amount);

/** Round spot. The stops are [position, alpha, colour]. */
export function spot(size: number, stops: readonly (readonly [number, number, Rgb])[]): Sprite {
  return sprite(size, size, (ctx) => {
    const r = size / 2;
    const g = ctx.createRadialGradient(r, r, 0, r, r, r);
    for (const [at, alpha, color] of stops) g.addColorStop(at, rgba(color, alpha));
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, size, size);
  });
}
