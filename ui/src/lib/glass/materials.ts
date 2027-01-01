// The twelve materials as numbers: what they do to the picture behind them and which colours they bring.
// Everything that changes the brightness behind a text is known here, so the contrast can be calculated and tested.
import type { Appearance, Material, Palette } from '../types';
import { BLACK, channels, contrastOf, covered, coverFor, legible, luminanceOf, mixRgb, toRgb, WHITE, worstContrast, type Range, type Rgb } from './color';

/** What a glass does to the wallpaper behind it. Lengths in CSS pixels. */
export interface Optics {
  blur: number;
  saturate: number;
  /** Shift of the picture at the rim. */
  bend: number;
  /** Width of the rounded rim that bends the light. */
  bevel: number;
  /** Difference of the shift between red and blue, 0..1. */
  spread: number;
}

export const optics: Partial<Record<Material, Optics>> = {
  clearGlass: { blur: 3, saturate: 1.1, bend: 12, bevel: 12, spread: 0 },
  frostedGlass: { blur: 26, saturate: 1.45, bend: 0, bevel: 0, spread: 0 },
  smokedGlass: { blur: 12, saturate: 0.75, bend: 0, bevel: 0, spread: 0 },
  tintedGlass: { blur: 18, saturate: 1.25, bend: 0, bevel: 0, spread: 0 },
  liquidGlass: { blur: 5, saturate: 1.3, bend: 46, bevel: 26, spread: 0 },
  prismGlass: { blur: 7, saturate: 1.35, bend: 34, bevel: 24, spread: 0.55 },
};

const TEXT_TARGET = 6;
const SMALL_TARGET = 4.6;
/** Anything can be behind the window as long as the wallpaper has not been measured. */
export const UNKNOWN: Range = [BLACK, WHITE];

/** Share of the opacity slider a glass uses, its lower limit, and how far its highlights brighten the text area. */
const glassTint: Partial<Record<Material, { share: number; min: number; sheen: number }>> = {
  clearGlass: { share: 0.35, min: 0.12, sheen: 0.03 },
  frostedGlass: { share: 1, min: 0.2, sheen: 0.03 },
  smokedGlass: { share: 1, min: 0.5, sheen: 0.02 },
  tintedGlass: { share: 1, min: 0.3, sheen: 0.03 },
  liquidGlass: { share: 0.45, min: 0.15, sheen: 0.05 },
  prismGlass: { share: 0.55, min: 0.2, sheen: 0.06 },
};

export interface Body {
  /** Colour of the material itself. */
  base: Rgb;
  /** Strongest shade and highlight that `Glass.svelte` paints on it, as alpha of black and white. */
  down: number;
  up: number;
  /** Strength of its texture in both directions. */
  texture: number;
}

export function bodyOf(material: Material, p: Palette): Body {
  const surface = toRgb(p.surface);
  const dark = p.scheme === 'dark';
  // Smoke and carbon are dark in light looks, too.
  const deep = dark ? surface : toRgb(p.text);
  switch (material) {
    case 'smokedGlass': return { base: mixRgb(deep, toRgb('#0b0c0f'), dark ? 0.6 : 0.5), down: 0, up: 0, texture: 0 };
    case 'tintedGlass': return { base: mixRgb(surface, toRgb(p.accent), dark ? 0.15 : 0.16), down: 0, up: 0, texture: 0 };
    case 'paper': return { base: surface, down: 0, up: 0, texture: 0.05 };
    case 'brushedMetal': return { base: mixRgb(surface, toRgb(dark ? '#6d757f' : '#c3c9d0'), dark ? 0.24 : 0.55), down: 0.06, up: dark ? 0.07 : 0.32, texture: 0.05 };
    case 'chrome': return { base: mixRgb(surface, toRgb(dark ? '#59626e' : '#dfe4ea'), dark ? 0.2 : 0.6), down: dark ? 0.32 : 0.1, up: dark ? 0.12 : 0.6, texture: 0 };
    case 'gold': return { base: mixRgb(surface, toRgb(dark ? '#46300c' : '#ecd08a'), dark ? 0.78 : 0.74), down: dark ? 0.3 : 0.07, up: dark ? 0.12 : 0.34, texture: 0 };
    case 'carbon': return { base: mixRgb(deep, toRgb('#17181b'), 0.72), down: 0, up: 0.06, texture: 0.05 };
    default: return { base: surface, down: 0, up: 0, texture: 0 };
  }
}

export interface Skin {
  /** Colours for everything inside of the surface, as CSS variables. */
  vars: Record<string, string>;
  /** Opacity of the tint above the wallpaper, 1 for opaque materials. */
  opacity: number;
  /** Everything a text can lie on. */
  range: Range;
}

/**
 * Colours of a surface. Text keeps the colour of the palette wherever that is readable. Otherwise the tint gets
 * denser first, then the text moves towards black or white, so it always reaches at least 4.5:1.
 */
export function skinOf(material: Material, look: Pick<Appearance, 'palette' | 'surface'>, backdrop: Range): Skin {
  const p = look.palette;
  const { base, down, up, texture } = bodyOf(material, p);
  const solid: Range = [mixRgb(base, BLACK, down + texture), mixRgb(base, WHITE, up + texture)];
  const glass = glassTint[material];
  // On smoke and carbon in light looks the light colours of the palette become the text.
  const own = toRgb(p.text);
  const rate = (c: Rgb) => worstContrast(c, solid);
  const wanted = [toRgb(p.surface), toRgb(p.bg)].reduce((best, c) => (rate(best) >= TEXT_TARGET || rate(best) >= rate(c) ? best : c), own);
  const opacity = glass ? coverFor(wanted, base, backdrop, glass.sheen, Math.min(TEXT_TARGET, contrastOf(wanted, base) - 0.4), Math.max(glass.min, look.surface.opacity * glass.share)) : 1;
  const range = glass ? covered(backdrop, base, opacity, glass.sheen) : solid;

  const text = legible(wanted, range, SMALL_TARGET);
  const muted = legible(wanted === own ? toRgb(p.muted) : mixRgb(text, base, 0.32), range, SMALL_TARGET);
  const accent = legible(toRgb(p.accent), range, SMALL_TARGET);
  const accent2 = legible(toRgb(p.accent2), range, SMALL_TARGET);
  const onAccent = contrastOf(accent, toRgb('#0b0d12')) >= contrastOf(accent, WHITE) ? '11 13 18' : '255 255 255';
  return {
    opacity,
    range,
    vars: {
      '--text': `rgb(${channels(text)})`,
      '--text-rgb': channels(text),
      '--muted': `rgb(${channels(muted)})`,
      '--accent': `rgb(${channels(accent)})`,
      '--accent-rgb': channels(accent),
      '--on-accent': `rgb(${onAccent})`,
      '--accent2': `rgb(${channels(accent2)})`,
      '--accent2-rgb': channels(accent2),
      '--glass-base': channels(base),
      '--glass-opacity': opacity.toFixed(2),
      '--glass-down': String(down),
      '--glass-up': String(up),
      'color-scheme': luminanceOf(text) > luminanceOf(base) ? 'dark' : 'light',
    },
  };
}
