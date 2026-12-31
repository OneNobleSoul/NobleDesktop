import type { Locale } from '../../state/i18n.svelte';
import { daysBetween } from './calendar';
import { quotes } from './quotes';

/** Longer lines would not fit on a widget. */
const MAX_LINE = 280;

/** The lines of the user, or the built-in ones while there are none. */
export function linesOf(own: string, locale: Locale): readonly string[] {
  const lines = own.split(/\r?\n/).map((line) => line.trim().slice(0, MAX_LINE)).filter(Boolean);
  return lines.length ? lines : quotes[locale];
}

/** A step that shares no divisor with the length visits every line before one repeats. */
function stride(length: number): number {
  const shared = (a: number, b: number): number => (b ? shared(b, a % b) : a);
  let step = Math.max(1, Math.floor(length * 0.38));
  while (shared(length, step) !== 1) step++;
  return step;
}

/** Same line all day, another one tomorrow. `skip` goes on from there. */
export function lineOfDay(lines: readonly string[], day: Date, skip = 0): string {
  const n = lines.length;
  if (!n) return '';
  const index = daysBetween(new Date(2024, 0, 1), day) + skip;
  return lines[((((index % n) + n) % n) * stride(n)) % n]!;
}
