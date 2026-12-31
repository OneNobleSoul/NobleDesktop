// Brightness of the wallpaper on a coarse grid, to know what lies behind a text.
import type { Range, Rgb } from './color';
import { luminanceOf } from './color';
import type { Area } from './screen';

export interface Samples { data: Uint8ClampedArray; width: number; height: number }

/** Darkest and lightest cell inside of an area, given in parts of the whole picture. */
export function extremes(samples: Samples, area: Area): Range {
  const { data, width, height } = samples;
  const x0 = Math.max(0, Math.floor(area.x * width));
  const y0 = Math.max(0, Math.floor(area.y * height));
  const x1 = Math.min(width - 1, Math.floor((area.x + area.w) * width));
  const y1 = Math.min(height - 1, Math.floor((area.y + area.h) * height));
  let dark: Rgb = [128, 128, 128];
  let light: Rgb = dark;
  let low = Infinity;
  let high = -Infinity;
  for (let y = y0; y <= y1; y++) {
    for (let x = x0; x <= x1; x++) {
      const i = (y * width + x) * 4;
      const c: Rgb = [data[i]!, data[i + 1]!, data[i + 2]!];
      const l = luminanceOf(c);
      if (l < low) [low, dark] = [l, c];
      if (l > high) [high, light] = [l, c];
    }
  }
  return [dark, light];
}

const GRID = { width: 48, height: 27 };
let probe: CanvasRenderingContext2D | null | undefined;

/** Null when the picture must not be read, for example an image from another origin. */
export function sample(picture: HTMLCanvasElement): Samples | null {
  probe ??= Object.assign(document.createElement('canvas'), GRID).getContext('2d', { willReadFrequently: true });
  if (!probe) return null;
  try {
    probe.imageSmoothingQuality = 'high';
    probe.drawImage(picture, 0, 0, GRID.width, GRID.height);
    return { ...GRID, data: probe.getImageData(0, 0, GRID.width, GRID.height).data };
  } catch {
    // The probe stays unreadable after a foreign picture, so the next call needs a new one.
    probe = undefined;
    return null;
  }
}
