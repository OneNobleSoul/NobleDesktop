// Still pictures of the current wallpaper, and blurred copies that all surfaces of a window share.
import { call } from '../ipc';
import { renderStill, sceneTime } from '../scenes';
import type { Appearance, Fit } from '../types';
import type { Optics } from './materials';
import type { Area } from './screen';

/** Longer side of the still. Every glass blurs a little, so more would be invisible. */
const LONG_SIDE = 640;

export function stillSize(w: number, h: number): { width: number; height: number } {
  const scale = LONG_SIDE / Math.max(w, h, 1);
  return { width: Math.max(1, Math.round(w * scale)), height: Math.max(1, Math.round(h * scale)) };
}

/** Where a picture lands on the screen, like CSS `object-fit`. */
export function fitArea(fit: Fit, picture: { w: number; h: number }, view: { w: number; h: number }): Area {
  if (fit === 'stretch') return { x: 0, y: 0, w: view.w, h: view.h };
  const sx = view.w / picture.w;
  const sy = view.h / picture.h;
  const scale = fit === 'center' ? 1 : fit === 'cover' ? Math.max(sx, sy) : Math.min(sx, sy);
  const w = picture.w * scale;
  const h = picture.h * scale;
  return { x: (view.w - w) / 2, y: (view.h - h) / 2, w, h };
}

function canvasOf(width: number, height: number): [HTMLCanvasElement, CanvasRenderingContext2D | null] {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  return [canvas, canvas.getContext('2d')];
}

interface Loaded { image: CanvasImageSource; w: number; h: number }

function loadImage(url: string, readable: boolean): Promise<Loaded> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    if (readable) image.crossOrigin = 'anonymous';
    image.onload = () => resolve({ image, w: image.naturalWidth, h: image.naturalHeight });
    image.onerror = () => reject(new Error('image'));
    image.src = url;
  });
}

/** First picture of a video. Following the running video would cost as much as a second player. */
function loadVideo(url: string): Promise<Loaded> {
  return new Promise((resolve, reject) => {
    const video = document.createElement('video');
    video.muted = true;
    video.preload = 'auto';
    video.onloadeddata = () => resolve({ image: video, w: video.videoWidth, h: video.videoHeight });
    video.onerror = () => reject(new Error('video'));
    video.src = url;
  });
}

let file: { path: string; loaded: Promise<Loaded> } | undefined;

function load(kind: 'image' | 'video', path: string): Promise<Loaded> {
  if (file?.path !== path) {
    const loaded = call('file_url', { path }).then((url) => (kind === 'video' ? loadVideo(url) : loadImage(url, true).catch(() => loadImage(url, false))));
    file = { path, loaded };
  }
  return file.loaded;
}

/** The wallpaper as the wallpaper window shows it right now, small and without its blur. */
export async function takeStill(look: Appearance, view: { w: number; h: number }): Promise<HTMLCanvasElement> {
  const { wallpaper: wp, palette } = look;
  const { width, height } = stillSize(view.w, view.h);
  let canvas: HTMLCanvasElement;
  let ctx: CanvasRenderingContext2D | null;
  if (wp.kind === 'scene') {
    canvas = await renderStill({ scene: wp.scene, palette, seed: wp.seed, speed: wp.speed }, width, height, sceneTime());
    ctx = canvas.getContext('2d');
  } else {
    const loaded = wp.kind !== 'color' && wp.path ? await load(wp.kind, wp.path).catch(() => null) : null;
    [canvas, ctx] = canvasOf(width, height);
    if (ctx) {
      ctx.fillStyle = palette.bg;
      ctx.fillRect(0, 0, width, height);
      if (loaded) {
        const a = fitArea(wp.fit, loaded, view);
        const s = width / view.w;
        ctx.drawImage(loaded.image, a.x * s, a.y * s, a.w * s, a.h * s);
      }
    }
  }
  if (ctx && wp.dim > 0) {
    ctx.fillStyle = `rgb(0 0 0 / ${wp.dim})`;
    ctx.fillRect(0, 0, width, height);
  }
  return canvas;
}

/** Blurred copy. The border is stretched outwards first, otherwise the blur would fade to transparent there. */
export function soften(still: HTMLCanvasElement, optics: Pick<Optics, 'blur' | 'saturate'>, extraBlur: number, viewWidth: number): HTMLCanvasElement {
  const { width: w, height: h } = still;
  const [out, ctx] = canvasOf(w, h);
  if (!ctx) return out;
  const blur = (Math.hypot(optics.blur, extraBlur) * w) / viewWidth;
  const m = Math.ceil(blur * 2.5);
  const [padded, pad] = canvasOf(w + 2 * m, h + 2 * m);
  if (!pad) return out;
  const columns = [[0, 1, 0, m], [0, w, m, w], [w - 1, 1, m + w, m]] as const;
  const rows = [[0, 1, 0, m], [0, h, m, h], [h - 1, 1, m + h, m]] as const;
  for (const [sx, sw, dx, dw] of columns) for (const [sy, sh, dy, dh] of rows) pad.drawImage(still, sx, sy, sw, sh, dx, dy, dw, dh);
  ctx.filter = `blur(${blur.toFixed(2)}px) saturate(${optics.saturate})`;
  ctx.drawImage(padded, -m, -m);
  return out;
}
