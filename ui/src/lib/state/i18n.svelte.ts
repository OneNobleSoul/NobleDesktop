import type { Language, LocalText } from '../types';

export type Locale = 'de' | 'en';

const systemLocale = (): Locale => (typeof navigator !== 'undefined' && navigator.language.toLowerCase().startsWith('de') ? 'de' : 'en');

export const locale = $state<{ current: Locale }>({ current: systemLocale() });

export function setLanguage(language: Language): void {
  locale.current = language === 'auto' ? systemLocale() : language;
  if (typeof document !== 'undefined') document.documentElement.lang = locale.current;
}

type Entry = readonly [de: string, en: string];

/**
 * Every text is a pair of German and English, so no translation can be missing.
 * Placeholders are written as `{name}`.
 */
export function translator<const T extends Record<string, Entry>>(dict: T) {
  return (key: keyof T, vars?: Record<string, string | number>): string => {
    const text: string = dict[key][locale.current === 'de' ? 0 : 1];
    return vars ? text.replace(/\{(\w+)\}/g, (whole, name: string) => (name in vars ? String(vars[name]) : whole)) : text;
  };
}

export const local = (text: LocalText): string => (typeof text === 'string' ? text : text[locale.current]);

const tag = () => (locale.current === 'de' ? 'de-DE' : 'en-GB');
export const formatNumber = (n: number, digits = 0): string => n.toLocaleString(tag(), { maximumFractionDigits: digits, minimumFractionDigits: digits });
export const formatDate = (d: Date | number, options: Intl.DateTimeFormatOptions): string => new Intl.DateTimeFormat(tag(), options).format(d);

export function formatBytes(bytes: number): string {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  let n = Math.max(0, bytes);
  while (n >= 1024 && i < units.length - 1) {
    n /= 1024;
    i++;
  }
  return `${formatNumber(n, i === 0 || n >= 100 ? 0 : 1)} ${units[i]}`;
}
