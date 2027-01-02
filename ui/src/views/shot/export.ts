import type { Doc } from './marks';
import { paintAll } from './paint';

/**
 * Chromium makes the PNG in the pauses between two frames. While nothing moves on the page there are none, and it
 * only begins or goes on after 1 or 6.7 seconds. So this asks for frames until it is done.
 */
async function pngOf(canvas: HTMLCanvasElement): Promise<Blob | null> {
  const next = () => { frame = requestAnimationFrame(next); };
  let frame = requestAnimationFrame(next);
  try {
    return await new Promise((done) => canvas.toBlob(done, 'image/png'));
  } finally {
    cancelAnimationFrame(frame);
  }
}

/**
 * The finished PNG: one flat picture in the size of the crop, made anew from the original and the marks. What
 * lies outside of the crop never gets onto this canvas.
 */
export async function flatten(picture: CanvasImageSource, { crop, marks }: Doc): Promise<Uint8Array> {
  const canvas = document.createElement('canvas');
  [canvas.width, canvas.height] = [crop.w, crop.h];
  try {
    // In normal memory, because a graphics card may round colours.
    const ctx = canvas.getContext('2d', { alpha: false, willReadFrequently: true });
    if (!ctx) throw new Error('the picture is too large');
    ctx.translate(-crop.x, -crop.y);
    paintAll(ctx, picture, crop, marks);
    const blob = await pngOf(canvas);
    if (!blob) throw new Error('the picture is too large');
    return new Uint8Array(await blob.arrayBuffer());
  } finally {
    // Otherwise more than 100 MB wait for the next cleaning.
    canvas.width = canvas.height = 0;
  }
}
