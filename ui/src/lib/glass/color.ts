// Colour math for surfaces and effects. Channels are 0..255.
import { parseHex } from '../theme';

export type Rgb = readonly [r: number, g: number, b: number];

export const BLACK: Rgb = [0, 0, 0];
export const WHITE: Rgb = [255, 255, 255];

export const toRgb = (hex: string): Rgb => parseHex(hex);
export const rgba = (c: Rgb, alpha: number): string => `rgb(${Math.round(c[0])} ${Math.round(c[1])} ${Math.round(c[2])} / ${alpha})`;
export const channels = (c: Rgb): string => c.map(Math.round).join(' ');

/** `amount` 0 is `a`, 1 is `b`. The same math as `b` with this alpha lying on `a`. */
export const mixRgb = (a: Rgb, b: Rgb, amount: number): Rgb => [
  a[0] + (b[0] - a[0]) * amount,
  a[1] + (b[1] - a[1]) * amount,
  a[2] + (b[2] - a[2]) * amount,
];

const linear = (v: number): number => {
  const c = v / 255;
  return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
};

/** WCAG relative luminance, 0..1. */
export const luminanceOf = (c: Rgb): number => 0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2]);

export function contrastOf(a: Rgb, b: Rgb): number {
  const x = luminanceOf(a);
  const y = luminanceOf(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

/** Darkest and lightest colour that can lie behind a text. */
export type Range = readonly [dark: Rgb, light: Rgb];

/** Lowest contrast of `c` against everything between both ends. 1 when its own brightness lies in between. */
export function worstContrast(c: Rgb, [dark, light]: Range): number {
  const own = luminanceOf(c);
  if (own > luminanceOf(dark) && own < luminanceOf(light)) return 1;
  return Math.min(contrastOf(c, dark), contrastOf(c, light));
}

/** Moves a colour towards white or black until it reaches the contrast. Stays unchanged when it already does. */
export function legible(c: Rgb, range: Range, target: number): Rgb {
  if (worstContrast(c, range) >= target) return c;
  const goal = worstContrast(WHITE, range) >= worstContrast(BLACK, range) ? WHITE : BLACK;
  for (let amount = 0.05; amount < 1; amount += 0.05) {
    const next = mixRgb(c, goal, amount);
    if (worstContrast(next, range) >= target) return next;
  }
  return goal;
}

const lay = (color: Rgb, alpha: number, [dark, light]: Range): Range => [mixRgb(dark, color, alpha), mixRgb(light, color, alpha)];

/** What is left of a backdrop below a tint and a white sheen of up to `sheen`. */
export function covered(backdrop: Range, tint: Rgb, opacity: number, sheen: number): Range {
  const [dark, light] = lay(tint, opacity, backdrop);
  return [dark, mixRgb(light, WHITE, sheen)];
}

/** Lowest opacity of a tint, in steps of 0.05 from `min`, that keeps the text readable. */
export function coverFor(text: Rgb, tint: Rgb, backdrop: Range, sheen: number, target: number, min: number): number {
  for (let opacity = min; opacity < 1; opacity += 0.05) {
    if (worstContrast(text, covered(backdrop, tint, opacity, sheen)) >= target) return opacity;
  }
  return 1;
}
