// Song texts from lrclib.net, only when the module `lyrics` is switched on.

import { isTauri } from '$lib/ipc';
import { enabled } from '$lib/state/app.svelte';
import { locale } from '$lib/state/i18n.svelte';
import type { MediaState } from '$lib/types';
import { isPreview } from '$lib/widgets/context';
import { demoSong } from './demo';
import { parseLrc } from './lrc';
import { findLyrics, wait, type Found } from './lrclib';
import { songOf, type Song } from './song';

export interface LyricLine { at: number; text: string }
export interface Lyrics {
  /** `off` means the module is switched off, `none` that the service does not know the song. */
  status: 'off' | 'idle' | 'loading' | 'none' | 'ready' | 'error';
  /** With times in milliseconds, sorted. Empty when only the plain text is known. */
  lines: LyricLine[];
  plain: string;
}

/** Index of the line sung at this moment, -1 before the first one. */
export function lineAt(lines: LyricLine[], positionMs: number): number {
  let at = -1;
  while (at + 1 < lines.length && lines[at + 1]!.at <= positionMs) at++;
  return at;
}

const bare = (status: Lyrics['status']): Lyrics => ({ status, lines: [], plain: '' });
const OFF = bare('off');
const IDLE = bare('idle');
const LOADING = bare('loading');
const NONE = bare('none');
const FAILED = bare('error');

export function readLyrics({ synced, plain }: Found): Lyrics {
  const lines = parseLrc(synced);
  const text = plain.trim() || lines.map((line) => line.text).join('\n').trim();
  return text ? { status: 'ready', lines, plain: text } : NONE;
}

// Storage ---------------------------------------------------------------------
// All windows share it, so a song that is shown in two of them is only asked for once.

const KEY = 'noble.lyrics';
const MAX_SONGS = 40;
const MAX_CHARS = 400_000;
/** The collection grows, so an unknown song gets another chance. */
const UNKNOWN_MS = 7 * 864e5;

interface Stored extends Found { key: string; at: number }

const isStored = (x: unknown): x is Stored =>
  x !== null && typeof x === 'object' && 'key' in x && 'at' in x && typeof x.at === 'number' && 'synced' in x && typeof x.synced === 'string' && 'plain' in x && typeof x.plain === 'string';

function stored(): Stored[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(list) ? list.filter(isStored) : [];
  } catch {
    return [];
  }
}

function recall(key: string): Lyrics | null {
  const known = stored().find((x) => x.key === key);
  if (!known) return null;
  const lyrics = readLyrics(known);
  return lyrics === NONE && Date.now() - known.at > UNKNOWN_MS ? null : lyrics;
}

function remember(key: string, found: Found): Lyrics {
  let size = 0;
  const list = [{ key, at: Date.now(), ...found }, ...stored().filter((x) => x.key !== key)]
    .slice(0, MAX_SONGS)
    .filter((x) => (size += x.synced.length + x.plain.length) <= MAX_CHARS);
  try {
    localStorage.setItem(KEY, JSON.stringify(list));
  } catch {
    // Without storage every window asks for itself.
  }
  return readLyrics(found);
}

/** What the user listened to does not stay behind when the module is switched off. */
function forget(): void {
  try {
    localStorage.removeItem(KEY);
  } catch {
    // Nothing was stored then.
  }
}

// Loading ---------------------------------------------------------------------

/** Skipping through an album asks for nothing, and players report the length a moment later. */
const SETTLE_MS = 500;

/** One after another for the same song, also across windows. */
const alone = <T>(key: string, signal: AbortSignal, work: () => Promise<T>): Promise<T> =>
  'locks' in navigator ? navigator.locks.request(`${KEY}:${key}`, { signal }, work) : work();

export async function loadLyrics(song: Song, signal: AbortSignal): Promise<Lyrics> {
  const { title, artist, album, seconds } = song;
  const key = [title, artist, album, seconds].join('\n').toLowerCase();
  const known = recall(key);
  if (known) return known;
  await wait(SETTLE_MS, signal);
  if (!navigator.onLine) throw new Error('offline');
  return alone(key, signal, async () => recall(key) ?? remember(key, (await findLyrics(song, signal)) ?? { synced: '', plain: '' }));
}

/** Follows the player. Call it while a component starts. */
export function useLyrics(media: () => MediaState): { readonly value: Lyrics } {
  const demo = isPreview() || !isTauri;
  const on = $derived(enabled('lyrics'));
  // As text, so that a new position in the same song changes nothing.
  const wanted = $derived(on ? JSON.stringify(songOf(media())) : 'null');
  let answer = $state.raw<{ wanted: string; lyrics: Lyrics }>();
  const title = $derived(media().title);
  const sample = $derived(demo ? readLyrics(demoSong(title, locale.current)) : NONE);
  const value = $derived.by((): Lyrics => {
    if (!on) return OFF;
    if (!media().available) return IDLE;
    if (demo) return sample;
    if (wanted === 'null') return NONE;
    return answer?.wanted === wanted ? answer.lyrics : LOADING;
  });

  $effect(() => {
    if (!on && !demo) forget();
  });
  $effect(() => {
    const id = wanted;
    const song = JSON.parse(id) as Song | null;
    if (!song || demo) return;
    const abort = new AbortController();
    const load = () => {
      loadLyrics(song, abort.signal).then(
        (lyrics) => (answer = { wanted: id, lyrics }),
        () => {
          if (!abort.signal.aborted) answer = { wanted: id, lyrics: FAILED };
        },
      );
    };
    const again = () => answer?.lyrics === FAILED && load();
    load();
    window.addEventListener('online', again);
    return () => {
      window.removeEventListener('online', again);
      abort.abort();
    };
  });

  return { get value() { return value; } };
}
