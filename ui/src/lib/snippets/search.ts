import { fold, fuzzy } from '$lib/tools/fuzzy';
import type { TextSnippet } from './store';

/** Hits in the title first, then those where every word stands in the keywords or the text. */
export function searchSnippets(list: TextSnippet[], query: string): TextSnippet[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return list;
  const hits = list.flatMap((snippet) => {
    const title = fuzzy(query, snippet.title);
    if (title) return [{ snippet, score: title.score }];
    const label = fold(`${snippet.title} ${snippet.keywords}`);
    const text = snippet.text.toLowerCase();
    return words.every((word) => label.includes(fold(word)) || text.includes(word)) ? [{ snippet, score: -1 }] : [];
  });
  return hits.sort((a, b) => b.score - a.score).map((hit) => hit.snippet);
}
