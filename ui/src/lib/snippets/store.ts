// The only place that knows how a text snippet is stored: its text lies in base64, so that a virus scanner does
// not take the whole list because of one payload. This is no encryption.
import { items } from '$lib/ipc';
import { base64Encode } from '$lib/tools/encode';
import type { StoredSnippet } from '$lib/types';

export type TextSnippet = Omit<StoredSnippet, 'text64'> & { text: string };

/** Characters, the same as in the backend. */
export const MAX_TITLE = 100;
export const MAX_TEXT = 20_000;
export const MAX_KEYWORDS = 200;

function decode(text64: unknown): string {
  try {
    // A mark at the beginning belongs to the text.
    return new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(Uint8Array.from(atob(text64 as string), (c) => c.charCodeAt(0)));
  } catch {
    return '';
  }
}

/** Sorted by title. Entries without a readable text are left out. */
export const decoded = (list: readonly StoredSnippet[]): TextSnippet[] =>
  list
    .map(({ text64, ...rest }) => ({ ...rest, text: decode(text64) }))
    .filter((snippet) => snippet.text)
    .sort((a, b) => a.title.localeCompare(b.title));

const store = items('snippets');

export const snippets = {
  list: async (): Promise<TextSnippet[]> => decoded(await store.list()),
  /** Only the given fields change. */
  save: ({ text, ...rest }: Partial<TextSnippet>): Promise<StoredSnippet> => store.save({ ...rest, ...(text !== undefined && { text64: base64Encode(text) }) }),
  remove: store.remove,
  onChange: store.onChange,
};

/** Cuts by characters, because half an emoji cannot be stored. */
const cut = (text: string, max: number): string => Array.from(text.slice(0, 2 * max)).slice(0, max).join('');

/** The first line with something in it, as a title. */
export const firstLine = (text: string): string => cut(/\S.*/.exec(text)?.[0].trimEnd() ?? '', MAX_TITLE);

/** The beginning for a list, without line breaks: the first line of JSON is only a brace. */
export const oneLine = (text: string): string => cut(text.slice(0, 400).replace(/\s+/g, ' ').trim(), 120);
