// Text helpers that work without writing a regular expression.

/** Words of a sentence, an identifier or a file name. */
export function words(text: string): string[] {
  return (
    text
      .replace(/(\p{Ll}|\d)(\p{Lu})/gu, '$1 $2')
      .replace(/(\p{Lu})(\p{Lu}\p{Ll})/gu, '$1 $2')
      .match(/[\p{L}\p{N}]+/gu) ?? []
  );
}

const capital = (word: string) => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase();

/** Names like `NobleDesktop` keep their capitals, `LOUD WORDS` do not. */
export const titleCase = (text: string): string =>
  text.replace(/[\p{L}\p{N}][\p{L}\p{N}'’]*/gu, (w) => (w === w.toUpperCase() ? capital(w) : w.charAt(0).toUpperCase() + w.slice(1)));
export const camelCase = (text: string): string => words(text).map((w, i) => (i ? capital(w) : w.toLowerCase())).join('');
export const pascalCase = (text: string): string => words(text).map(capital).join('');
export const snakeCase = (text: string): string => words(text).join('_').toLowerCase();
export const kebabCase = (text: string): string => words(text).join('-').toLowerCase();

const GERMAN: Record<string, string> = { ä: 'ae', ö: 'oe', ü: 'ue', ß: 'ss' };

/** For addresses and file names: only a-z, 0-9 and hyphens. */
export const slug = (text: string): string =>
  text.toLowerCase().normalize('NFC').replace(/[äöüß]/g, (c) => GERMAN[c]!).normalize('NFD').replace(/\p{M}/gu, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

const lines = (text: string) => text.split(/\r?\n/);

export const sortLines = (text: string, language: string): string => lines(text).sort(new Intl.Collator(language, { numeric: true }).compare).join('\n');
export const uniqueLines = (text: string): string => [...new Set(lines(text))].join('\n');
export const trimLines = (text: string): string => lines(text).map((l) => l.trim()).filter(Boolean).join('\n');
export const joinLines = (text: string): string => lines(text).map((l) => l.trim()).filter(Boolean).join(' ');
export const numberLines = (text: string): string => lines(text).map((l, i) => `${i + 1}. ${l}`).join('\n');

const segments = (text: string) => Array.from(new Intl.Segmenter().segment(text), (s) => s.segment);
/** Keeps emoji and combined characters together. */
export const reverse = (text: string): string => segments(text).reverse().join('');

export interface TextCount { characters: number; withoutSpaces: number; words: number; lines: number; bytes: number }

export function count(text: string): TextCount {
  const all = segments(text);
  return {
    characters: all.length,
    withoutSpaces: all.filter((c) => c.trim()).length,
    words: text.trim() ? text.trim().split(/\s+/).length : 0,
    lines: text ? lines(text).length : 0,
    bytes: new TextEncoder().encode(text).length,
  };
}
