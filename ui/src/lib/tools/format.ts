import type { Locale } from '../state/i18n.svelte';

/** Up to 12 significant digits. Very large and very small numbers use an exponent. */
export function formatResult(value: number, locale: Locale, grouping = true): string {
  const n = Number(value.toPrecision(12));
  const abs = Math.abs(n);
  if (abs !== 0 && (abs >= 1e15 || abs < 1e-6)) {
    const text = n.toExponential().replace('e+', 'e');
    return locale === 'de' ? text.replace('.', ',') : text;
  }
  return n.toLocaleString(locale === 'de' ? 'de-DE' : 'en-GB', { maximumSignificantDigits: 12, useGrouping: grouping });
}
