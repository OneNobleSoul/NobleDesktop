import { fuzzy } from '$lib/tools/fuzzy';
import type { Locale } from '$lib/state/i18n.svelte';
import type { LocalText, Look } from '$lib/types';
import type { Entry } from './entries';

export type Hit = { ranges: [number, number][]; name: string } & ({ type: 'place'; entry: Entry } | { type: 'look'; look: Look });

const text = (value: LocalText | undefined, language: Locale): string => (typeof value === 'string' ? value : (value?.[language] ?? ''));

/** Places and looks for a query, best first. Words in the other language and synonyms count less. */
export function find(query: string, entries: readonly Entry[], looks: readonly Look[], language: Locale, limit = 9): Hit[] {
  if (!query.trim()) return [];
  const other: Locale = language === 'de' ? 'en' : 'de';
  const hits: { hit: Hit; score: number }[] = [];
  for (const entry of entries) {
    const name = text(entry.name, language);
    const direct = fuzzy(query, name);
    if (direct) {
      hits.push({ hit: { type: 'place', entry, name, ranges: direct.ranges }, score: direct.score });
      continue;
    }
    const near = fuzzy(query, `${name} ${text(entry.words, language)}`) ?? fuzzy(query, `${text(entry.name, other)} ${text(entry.words, other)}`);
    if (near && near.score > 40) hits.push({ hit: { type: 'place', entry, name, ranges: [] }, score: near.score - 25 });
  }
  for (const look of looks) {
    const name = text(look.name, language);
    const match = fuzzy(query, name);
    if (match) hits.push({ hit: { type: 'look', look, name, ranges: match.ranges }, score: match.score - 5 });
  }
  return hits.sort((a, b) => b.score - a.score).slice(0, limit).map((h) => h.hit);
}
