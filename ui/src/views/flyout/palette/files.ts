// How the palette shows the files the index has found.
import AppWindow from '@lucide/svelte/icons/app-window';
import Link from '@lucide/svelte/icons/link';
import type { Component } from 'svelte';
import { formatBytes, formatDate, local } from '$lib/state/i18n.svelte';
import { shorten, trail } from '$lib/tools/folders';
import { joinRanges } from '$lib/tools/fuzzy';
import type { FileHit, FileKind } from '$lib/types';
import { extension, fileGlyph } from '../shelf/files';

export const FILTERS = ['all', 'files', 'folder', 'image', 'video', 'audio', 'document'] as const;
/** `all` also shows programs and commands, `files` everything but folders. */
export type FileFilter = (typeof FILTERS)[number];

/** What the index can filter by itself. */
export const kindOf = (filter: FileFilter): FileKind | null => (filter === 'all' || filter === 'files' ? null : filter);

const PROGRAMS = ['exe', 'lnk', 'msi', 'msix', 'appx', 'appref-ms', 'bat', 'cmd'];
const LINKS = ['lnk', 'url'];

export function hitGlyph(file: FileHit): Component {
  const type = extension(file.name);
  if (file.kind === 'folder') return fileGlyph({ name: file.name, isDir: true });
  return PROGRAMS.includes(type) ? AppWindow : type === 'url' ? Link : fileGlyph({ name: file.name, isDir: false });
}

/** Explorer never shows the endings of links either. */
export const shownName = (file: FileHit): string =>
  file.kind !== 'folder' && LINKS.includes(extension(file.name)) ? file.name.slice(0, -4) : file.name;

/** A link to a program that is in the list already. */
export const isDouble = (file: FileHit, programs: ReadonlySet<string>): boolean => extension(file.name) === 'lnk' && programs.has(shownName(file).toLowerCase());

export const place = (file: FileHit, searched: string[]): string => shorten(trail(file.path, searched).map(local), 58);

/** The time for files of today, the day for older ones. */
export function changed(file: FileHit, now: number): string {
  if (!file.modifiedAt) return '';
  const [day, today] = [new Date(file.modifiedAt), new Date(now)];
  if (day.toDateString() === today.toDateString()) return formatDate(day, { hour: '2-digit', minute: '2-digit' });
  return formatDate(day, { day: 'numeric', month: 'short', ...(day.getFullYear() === today.getFullYear() ? {} : { year: 'numeric' }) });
}

export const sizeOf = (file: FileHit): string => (file.kind === 'folder' ? '' : formatBytes(file.size));

// Highlighting. The index compares names the same way, see `fold` in files.rs.

const WRITTEN_OUT: Record<string, string> = { ä: 'ae', ö: 'oe', ü: 'ue', ß: 'ss', æ: 'ae', œ: 'oe', ø: 'o', ł: 'l', ı: 'i' };

/** Small letters without accents. `at` tells for each of them where it comes from. */
function fold(text: string): { key: string; at: [number, number][] } {
  let key = '';
  const at: [number, number][] = [];
  let i = 0;
  for (const char of text) {
    const small = char.toLowerCase();
    // macOS stores "ä" as "a" and a separate accent.
    const letters = char === '\u0308' && /[aou]$/.test(key) ? 'e' : WRITTEN_OUT[small] ?? (/[\s_-]/.test(char) ? ' ' : small.normalize('NFD').replace(/\p{M}/gu, ''));
    key += letters;
    for (let n = 0; n < letters.length; n++) at.push([i, i + char.length]);
    i += char.length;
  }
  return { key, at };
}

export const wordsOf = (query: string): string[] => fold(query).key.split(' ').filter(Boolean);

/** Parts of the text that match, and the words that do not appear in it. */
export function mark(text: string, words: string[]): { ranges: [number, number][]; rest: string[] } {
  const { key, at } = fold(text);
  const ranges: [number, number][] = [];
  const rest: string[] = [];
  for (const word of words) {
    const first = key.indexOf(word);
    if (first < 0) {
      rest.push(word);
      continue;
    }
    let hit = first;
    while (hit > 0 && /[\p{L}\p{N}]/u.test(key[hit - 1]!)) {
      const next = key.indexOf(word, hit + 1);
      if (next < 0) {
        hit = first;
        break;
      }
      hit = next;
    }
    ranges.push([at[hit]![0], at[hit + word.length - 1]![1]]);
  }
  return { ranges: joinRanges(ranges), rest };
}
