import { parseHex } from '../../theme';

const hex = (n: number): string => Math.round(Math.max(0, Math.min(255, n))).toString(16).padStart(2, '0');

/** Blends two hex colours, `t` 0 gives `a`, 1 gives `b`. */
export function mix(a: string, b: string, t: number): string {
  const x = parseHex(a);
  const y = parseHex(b);
  return `#${hex(x[0] + (y[0] - x[0]) * t)}${hex(x[1] + (y[1] - x[1]) * t)}${hex(x[2] + (y[2] - x[2]) * t)}`;
}

/** Shadows lean towards violet instead of grey, which keeps fur warm. */
const SHADOW = '#241a3a';

export interface Tones { top: string; base: string; low: string; far: string; line: string }

/** Light from above: one colour becomes a small ramp. */
export const tones = (fur: string): Tones => ({
  top: mix(fur, '#ffffff', 0.17),
  base: fur,
  low: mix(fur, SHADOW, 0.2),
  far: mix(fur, SHADOW, 0.34),
  line: mix(fur, SHADOW, 0.72),
});
