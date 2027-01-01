import type { Appearance, AppearancePart, LocalText, Look } from '$lib/types';
import { fold } from '$lib/tools/fuzzy';

const key = (part: AppearancePart): keyof Appearance => (part === 'material' ? 'surface' : part);

/** The desktop after applying `next`, with some parts of the current one kept. */
export function compose(current: Appearance, next: Appearance, keep: readonly AppearancePart[]): Appearance {
  const kept = Object.fromEntries(keep.map((part) => [key(part), current[key(part)]]));
  return { ...next, ...kept };
}

const both = (text: LocalText): string => (typeof text === 'string' ? text : `${text.de} ${text.en}`);

/** Words may appear in the name, the description or the tags. An empty tag matches every look. */
export function matches(look: Look, query: string, tag: string): boolean {
  if (tag && !look.tags.includes(tag)) return false;
  const text = fold([both(look.name), both(look.description), look.author, ...look.tags].join(' '));
  return fold(query).split(/\s+/).every((word) => text.includes(word));
}

/** Most used tags first, then by name. */
export function tagList(looks: readonly Look[]): string[] {
  const count = new Map<string, number>();
  for (const tag of looks.flatMap((l) => l.tags)) count.set(tag, (count.get(tag) ?? 0) + 1);
  return [...count].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([tag]) => tag);
}

/** Id of a new look: `[a-z0-9-]`, readable, and not taken yet. */
export function newLookId(name: string, taken: readonly string[]): string {
  const slug = fold(name.replaceAll('ß', 'ss')).replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 40) || 'look';
  let id = slug;
  for (let n = 2; taken.includes(id); n++) id = `${slug}-${n}`;
  return id;
}
