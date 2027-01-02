// Colours of the pixel version.
import type { Coat } from '../coats';
import { CLOTH, GOLD, INK as COAL, LEAF, NIGHT, RED } from '../wear/cloth';
import { mix, tones } from './colors';

/** Ink names in drawing order. 0 stays empty. */
export const INK = {
  outline: 1, fur: 2, low: 3, far: 4, stripe: 5, belly: 6, inner: 7, dark: 8, white: 9, nose: 10, tongue: 11,
  cloth: 12, fold: 13, gold: 14, red: 15, night: 16, leaf: 17, coal: 18,
} as const;

/** Fills for the paths of a `PixelFrame`. Some are only known to CSS. */
export const pixelInks = (c: Coat): string[] => {
  const t = tones(c.fur);
  return [
    'none', c.rim, c.fur, mix(c.fur, t.low, 0.8), t.far, c.stripes ?? t.low, c.belly ?? t.top, c.inner, c.line ?? t.line, '#ffffff', c.nose, '#ef8b95',
    CLOTH.base, CLOTH.low, GOLD.base, RED.base, NIGHT.base, LEAF.base, COAL.top,
  ];
};
