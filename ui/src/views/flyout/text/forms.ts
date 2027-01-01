import type { ScreenTextResult } from '$lib/types';

/** How the panel can lay out a text. */
export type Form = 'lines' | 'table' | 'single';

/** Longest text the backend copies, in characters. */
export const MAX_CHARS = 200_000;

/** Writes everything in one line. A word divided at the end of a line is joined again. */
export const oneLine = (lines: string): string =>
  lines
    // "Ein- und Ausgang" keeps its hyphen, "Bahn-\nhof" does not.
    .replace(/(\p{L})-\n(?=\p{Ll})(?!(?:und|oder|bzw|and|or)\b)/gu, '$1')
    .replace(/\s+/g, ' ')
    .trim();

/** The forms that make sense for a result. One line is missing when the text has no more than that. */
export function formsOf({ lines, table }: Pick<ScreenTextResult, 'lines' | 'table'>): Partial<Record<Form, string>> {
  return { lines, ...(table && { table }), ...(lines.trim().includes('\n') && { single: oneLine(lines) }) };
}

/** Distance of the tab stops in characters, so that every cell but very long ones fits before the next. */
export function columnWidth(table: string): number {
  const cells = table.split('\n').flatMap((row) => row.split('\t').slice(0, -1));
  return Math.min(32, 2 + cells.reduce((longest, cell) => Math.max(longest, [...cell].length), 4));
}
