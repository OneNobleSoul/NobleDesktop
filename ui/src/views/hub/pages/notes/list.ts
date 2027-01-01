import { fold } from '$lib/tools/fuzzy';
import type { Note } from '$lib/types';
import { firstLine } from '$lib/widgets/data/markdown';

export const noteTitle = (note: Pick<Note, 'title' | 'body'>): string => note.title.trim() || firstLine(note.body);

/** Text below the title in the list. Skips the line that already serves as title. */
export function excerpt(note: Pick<Note, 'title' | 'body'>): string {
  const title = noteTitle(note);
  for (const line of note.body.split('\n')) {
    const text = firstLine(line);
    if (text && text !== title) return text.slice(0, 120);
  }
  return '';
}

/** Pinned notes first, then the most recent. Every word has to appear somewhere. */
export function findNotes(notes: readonly Note[], query: string): Note[] {
  const words = fold(query).split(/\s+/).filter(Boolean);
  return notes
    .filter((n) => {
      const text = fold(`${n.title}\n${n.body}`);
      return words.every((w) => text.includes(w));
    })
    .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.updatedAt - a.updatedAt);
}

export interface Selection { start: number; end: number }

/** Puts marks around the selection, or removes them when they are already there. */
export function wrap(text: string, { start, end }: Selection, mark: string): { text: string; selection: Selection } {
  const inner = text.slice(start, end);
  const n = mark.length;
  if (text.slice(start - n, start) === mark && text.slice(end, end + n) === mark) {
    return { text: text.slice(0, start - n) + inner + text.slice(end + n), selection: { start: start - n, end: end - n } };
  }
  return { text: text.slice(0, start) + mark + inner + mark + text.slice(end), selection: { start: start + n, end: end + n } };
}

/** Puts a mark in front of every selected line, or removes it when all of them have it. */
export function prefix(text: string, { start, end }: Selection, mark: string): { text: string; selection: Selection } {
  const from = text.lastIndexOf('\n', start - 1) + 1;
  const next = text.indexOf('\n', end);
  const to = next < 0 ? text.length : next;
  const lines = text.slice(from, to).split('\n');
  const all = lines.every((l) => l.startsWith(mark));
  const changed = lines.map((l) => (all ? l.slice(mark.length) : l.startsWith(mark) ? l : mark + l)).join('\n');
  return { text: text.slice(0, from) + changed + text.slice(to), selection: { start: from, end: from + changed.length } };
}
