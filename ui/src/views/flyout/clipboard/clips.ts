import { firstLine, MAX_TEXT, type TextSnippet } from '$lib/snippets/store';
import type { ClipEntry, ClipKind } from '$lib/types';

export type Preview =
  | { kind: 'text' | 'code'; text: string; lines: number }
  | { kind: 'link'; host: string; rest: string }
  | { kind: 'color'; value: string }
  | { kind: 'image'; width: number; height: number }
  | { kind: 'files'; first: string; folder: string; more: number };

const MAX = 400;

/** The first lines of a text without the indentation they share. */
export function excerpt(text: string, maxLines: number): string {
  const lines = text.slice(0, MAX * 4).replace(/\t/g, '  ').split(/\r?\n/);
  while (lines.length && !lines[0]!.trim()) lines.shift();
  const shown = lines.slice(0, maxLines);
  const indent = Math.min(...shown.filter((l) => l.trim()).map((l) => l.search(/\S/)), 80);
  return shown.map((l) => l.slice(indent)).join('\n').slice(0, MAX).trimEnd();
}

export function preview(entry: ClipEntry): Preview {
  switch (entry.kind) {
    case 'color':
      return { kind: 'color', value: entry.text.trim() };
    case 'image':
      return { kind: 'image', width: entry.width, height: entry.height };
    case 'link':
      try {
        const url = new URL(entry.text.trim());
        const rest = decodeURI(url.pathname + url.search + url.hash);
        return { kind: 'link', host: url.host.replace(/^www\./, ''), rest: rest === '/' ? '' : rest };
      } catch {
        return { kind: 'text', text: excerpt(entry.text, 2), lines: 1 };
      }
    case 'files': {
      const paths = entry.text.split(/\r?\n/).filter(Boolean);
      const parts = (paths[0] ?? '').split(/[\\/]/).filter(Boolean);
      return { kind: 'files', first: parts.at(-1) ?? '', folder: parts.slice(0, -1).join('\\'), more: Math.max(0, paths.length - 1) };
    }
    default:
      return { kind: entry.kind, text: excerpt(entry.text, entry.kind === 'code' ? 4 : 2), lines: entry.text.trim().split('\n').length };
  }
}

/** A copied text as a text snippet, with its first line as the title. Nothing in it is replaced. */
export function asSnippet({ kind, text }: ClipEntry): Pick<TextSnippet, 'title' | 'text' | 'keywords' | 'fields'> | undefined {
  const title = firstLine(text);
  if (!['text', 'code', 'link'].includes(kind) || !title || text.length > MAX_TEXT) return undefined;
  return { title, text: text.replace(/\r\n?/g, '\n'), keywords: '', fields: [] };
}

export type ClipFilter = ClipKind | 'all';

export const filterClips = (clips: ClipEntry[], filter: ClipFilter): ClipEntry[] => (filter === 'all' ? clips : clips.filter((c) => c.kind === filter));

/** Name of the program without its extension, for example `Chrome`. */
export function sourceName(process: string): string {
  const stem = process.replace(/\.exe$/i, '');
  return stem.charAt(0).toUpperCase() + stem.slice(1);
}

/** Digit 1 to 9 for a quick paste. Plain digits only count while the search is empty. */
export function quickIndex(e: Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'altKey' | 'shiftKey'>, searching: boolean): number | null {
  if (e.altKey || e.shiftKey || (searching && !e.ctrlKey)) return null;
  const digit = /^(?:Digit|Numpad)([1-9])$/.exec(e.code)?.[1];
  return digit ? Number(digit) - 1 : null;
}
