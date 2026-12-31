// Clock faces and durations. All functions take the time as an argument, so tests can fix it.
import type { Locale } from '../../state/i18n.svelte';

export interface TimeParts { hours: string; minutes: string; seconds: string; suffix: '' | 'AM' | 'PM' }

const two = (n: number): string => String(n).padStart(2, '0');

export function timeParts(h: number, m: number, s: number, hour12: boolean): TimeParts {
  return {
    hours: hour12 ? String(h % 12 || 12) : two(h),
    minutes: two(m),
    seconds: two(s),
    suffix: hour12 ? (h < 12 ? 'AM' : 'PM') : '',
  };
}

const HOURS: Record<Locale, string[]> = {
  de: ['zwölf', 'eins', 'zwei', 'drei', 'vier', 'fünf', 'sechs', 'sieben', 'acht', 'neun', 'zehn', 'elf'],
  en: ['twelve', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven'],
};

/** Steps of five minutes. `next` counts towards the following hour, as in "halb vier". */
const STEPS: Record<Locale, { words: string; next: boolean }[]> = {
  de: [
    ['', false], ['fünf nach', false], ['zehn nach', false], ['Viertel nach', false], ['zwanzig nach', false], ['fünf vor halb', true],
    ['halb', true], ['fünf nach halb', true], ['zwanzig vor', true], ['Viertel vor', true], ['zehn vor', true], ['fünf vor', true],
  ].map(([words, next]) => ({ words: words as string, next: next as boolean })),
  en: [
    ['', false], ['five past', false], ['ten past', false], ['quarter past', false], ['twenty past', false], ['twenty-five past', false],
    ['half past', false], ['twenty-five to', true], ['twenty to', true], ['quarter to', true], ['ten to', true], ['five to', true],
  ].map(([words, next]) => ({ words: words as string, next: next as boolean })),
};

export interface SpokenTime { lead: string; hour: string }

/** "zehn nach" + "drei", rounded to five minutes like a person would say it. */
export function spokenTime(h: number, m: number, locale: Locale): SpokenTime {
  const rounded = Math.round(m / 5) * 5;
  const carry = rounded === 60;
  const step = STEPS[locale][carry ? 0 : rounded / 5]!;
  const hour = HOURS[locale][(h + (carry || step.next ? 1 : 0)) % 12]!;
  return { lead: step.words || (locale === 'de' ? 'es ist' : 'it’s'), hour };
}

/** `m:ss` below an hour, `h:mm:ss` above. */
export function countdownText(ms: number): string {
  const total = Math.max(0, Math.ceil(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  return h ? `${h}:${two(m)}:${two(total % 60)}` : `${m}:${two(total % 60)}`;
}

/** Position in a track, `3:07`. */
export function trackTime(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(total / 60)}:${two(total % 60)}`;
}

/** Two largest units of an uptime: `3 d 4 h`, `4 h 12 min`, `12 min`. */
export function uptimeText(sec: number): string {
  const min = Math.floor(sec / 60);
  const h = Math.floor(min / 60);
  const d = Math.floor(h / 24);
  if (d) return `${d} d ${h % 24} h`;
  return h ? `${h} h ${min % 60} min` : `${min} min`;
}
