// Draws the wallpaper as seen through a glass.
import type { Optics } from './materials';
import type { Area } from './screen';

const RINGS = 14;

/** Shift at a distance from the rim, both 0..1: a quarter circle like the edge of a poured drop. */
export const bendAt = (depth: number): number => 1 - Math.sqrt(1 - (1 - Math.min(1, Math.max(0, depth))) ** 2);

export interface Pane {
  /** Size and corner radius in canvas pixels. */
  w: number;
  h: number;
  radius: number;
  /** Canvas pixels per CSS pixel. */
  scale: number;
}

function refract(ctx: CanvasRenderingContext2D, picture: HTMLCanvasElement, area: Area, pane: Pane, bend: number, bevel: number): void {
  const { w, h, radius } = pane;
  const toSource = area.w / w;
  ctx.save();
  // Each ring lies inside of the previous one, so the clip only gets smaller.
  for (let i = 0; i <= RINGS; i++) {
    const depth = i / RINGS;
    const inset = depth * bevel;
    if (inset * 2 >= Math.min(w, h)) break;
    if (i > 0) {
      ctx.beginPath();
      ctx.roundRect(inset, inset, w - inset * 2, h - inset * 2, Math.max(0, radius - inset));
      ctx.clip();
    }
    // The picture gets squeezed towards the rim, but never beyond the edge of the monitor.
    const shift = bendAt(depth) * bend * toSource;
    const left = Math.min(shift, area.x);
    const top = Math.min(shift, area.y);
    const right = Math.min(shift, picture.width - area.x - area.w);
    const bottom = Math.min(shift, picture.height - area.y - area.h);
    ctx.drawImage(picture, area.x - left, area.y - top, area.w + left + right, area.h + top + bottom, 0, 0, w, h);
  }
  ctx.restore();
}

const CHANNELS = ['#f00', '#0f0', '#00f'] as const;
let scratch: CanvasRenderingContext2D | null | undefined;

export function paintGlass(ctx: CanvasRenderingContext2D, picture: HTMLCanvasElement, area: Area, pane: Pane, optics: Optics): void {
  const { w, h, scale } = pane;
  const bevel = Math.min(optics.bevel * scale, Math.min(w, h) / 3);
  const bend = optics.bend * scale;
  ctx.globalCompositeOperation = 'source-over';
  if (bend === 0) {
    ctx.drawImage(picture, area.x, area.y, area.w, area.h, 0, 0, w, h);
    return;
  }
  if (optics.spread === 0) {
    refract(ctx, picture, area, pane, bend, bevel);
    return;
  }
  scratch ??= document.createElement('canvas').getContext('2d');
  if (!scratch) return;
  if (scratch.canvas.width < w || scratch.canvas.height < h) {
    scratch.canvas.width = Math.max(w, scratch.canvas.width);
    scratch.canvas.height = Math.max(h, scratch.canvas.height);
  }
  ctx.clearRect(0, 0, w, h);
  CHANNELS.forEach((channel, i) => {
    scratch!.globalCompositeOperation = 'source-over';
    refract(scratch!, picture, area, pane, bend * (1 + (i - 1) * optics.spread), bevel);
    scratch!.globalCompositeOperation = 'multiply';
    scratch!.fillStyle = channel;
    scratch!.fillRect(0, 0, w, h);
    ctx.globalCompositeOperation = 'lighter';
    ctx.drawImage(scratch!.canvas, 0, 0, w, h, 0, 0, w, h);
  });
  ctx.globalCompositeOperation = 'source-over';
}
