import { contrast } from '$lib/theme';
import type { Palette } from '$lib/types';
import { toHex, toHsl, withContrast } from '../surface/color';

/** Contrast of the quiet colour for everything that has none of its own. */
const REST = 2;
/** Hues that are closer than this look like the same colour. */
const NEAR = 45;

const away = (a: number, b: number): number => Math.abs(((a - b + 540) % 360) - 180);

/** This hue, just light or dark enough for the contrast to the ground. */
function at(h: number, s: number, ground: string, wanted: number): string {
  const end = contrast('#ffffff', ground) >= contrast('#000000', ground) ? 1 : 0;
  const start = toHsl(ground).l;
  const steps = Array.from({ length: 101 }, (_, i) => toHex({ h, s, l: start + ((end - start) * i) / 100 }));
  return steps.find((color) => contrast(color, ground) >= wanted) ?? steps.at(-1)!;
}

/** Two more contrasts with a clear distance to the first one. */
function levels(own: number, dark: boolean): number[] {
  const steps = own < (dark ? 5.5 : 4.3) ? [1.5, 2.3] : own > 7.5 ? [1 / 1.6, 1 / 2.6] : [1 / 1.5, 1.6];
  return steps.map((step) => own * step);
}

/**
 * Colours for the three longest games and for all others, from the two accents of the look.
 * They differ in brightness as well, so they can be told apart without seeing the hues.
 */
export function gameTones({ scheme, accent, accent2, muted, surface }: Palette): [first: string, second: string, third: string, others: string] {
  const first = withContrast(accent, surface, 3);
  const a = toHsl(first);
  const b = toHsl(accent2);
  const natural = contrast(accent2, surface);
  const change = (level: number) => Math.abs(Math.log(level / natural));
  const [near, far] = levels(contrast(first, surface), scheme === 'dark').sort((x, y) => change(x) - change(y)) as [number, number];
  const second = b.s < 0.2 || away(a.h, b.h) < NEAR ? a.h + 160 : b.h;
  // In the middle of the larger gap between the other two.
  const middle = (a.h + second) / 2;
  const third = away(middle, a.h) >= 90 ? middle : middle + 180;
  return [first, at(second, Math.max(0.35, b.s), surface, near), at(third, 0.4, surface, far), at(toHsl(muted).h, 0.08, surface, REST)];
}
