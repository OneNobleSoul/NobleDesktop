// Client for https://lrclib.net, a free collection of song texts. No key, no account.
// Only title, artist, album and length of the song are sent.
import { cleanTitle, leadArtist, plainName, type Song } from './song';

/** `synced` is an LRC file. Both are empty for a song without words, or without a known text. */
export interface Found { synced: string; plain: string }

const API = 'https://lrclib.net/api';
/** The service asks programs to say who they are. Browsers do not let a page change `User-Agent`. */
const HEADERS = { 'Lrclib-Client': 'NobleDesktop (https://github.com/OneNobleSoul/NobleDesktop)' };
const TIMEOUT_MS = 15_000;
/** Recordings that differ more than this do not fit the times of the text. */
const SAME_SEC = 3;
const MAX_TEXT = 100_000;

interface Track extends Found { title: string; artist: string; seconds: number; instrumental: boolean }

const string = (value: unknown): string => (typeof value === 'string' ? value.slice(0, MAX_TEXT) : '');
function readTrack(value: unknown): Track | null {
  if (value === null || typeof value !== 'object') return null;
  const t = value as Record<string, unknown>;
  return {
    title: string(t.trackName), artist: string(t.artistName), seconds: typeof t.duration === 'number' ? t.duration : 0,
    instrumental: t.instrumental === true, synced: string(t.syncedLyrics), plain: string(t.plainLyrics),
  };
}

/** Fails as soon as the signal aborts. */
export const wait = (ms: number, signal: AbortSignal): Promise<void> =>
  new Promise((done, fail) => {
    const stop = () => {
      clearTimeout(timer);
      fail(signal.reason);
    };
    const timer = setTimeout(() => {
      signal.removeEventListener('abort', stop);
      done();
    }, ms);
    if (signal.aborted) stop();
    else signal.addEventListener('abort', stop, { once: true });
  });

/** Null when the service knows nothing. Fails when it does not answer. A busy service gets one more try. */
async function ask(path: string, query: Record<string, string | number>, signal: AbortSignal, patient = true): Promise<unknown> {
  const given = Object.entries(query).filter(([, value]) => value).map(([key, value]) => [key, String(value)]);
  const response = await fetch(`${API}/${path}?${new URLSearchParams(given)}`, {
    headers: HEADERS, credentials: 'omit', referrerPolicy: 'no-referrer', signal: AbortSignal.any([signal, AbortSignal.timeout(TIMEOUT_MS)]),
  });
  if (response.ok) return response.json();
  if (response.status === 404 || response.status === 400) return null;
  if (patient && (response.status === 429 || response.status === 503)) {
    const seconds = Number(response.headers.get('Retry-After')) || 2;
    await wait(Math.min(10, Math.max(1, seconds)) * 1000, signal);
    return ask(path, query, signal, false);
  }
  throw new Error(`lrclib.net: ${response.status}`);
}

/** The track that fits best. The times of another recording would be wrong, so then only the plain text counts. */
export function pick(song: Song, tracks: Track[]): Found | null {
  const title = plainName(song.title);
  const lead = plainName(leadArtist(song.artist));
  const distance = (t: Track) => (song.seconds && t.seconds ? Math.abs(t.seconds - song.seconds) : 0);
  const candidates = tracks
    .filter((t) => plainName(cleanTitle(t.title)) === title && plainName(t.artist).includes(lead))
    .sort((a, b) => distance(a) - distance(b));
  const close = candidates.filter((t) => distance(t) <= SAME_SEC);
  const best = close.find((t) => t.synced) ?? close.find((t) => t.instrumental || t.plain) ?? candidates.find((t) => t.plain);
  if (!best) return null;
  if (best.instrumental) return { synced: '', plain: '' };
  return { synced: distance(best) <= SAME_SEC ? best.synced : '', plain: best.plain };
}

export async function findLyrics(song: Song, signal: AbortSignal): Promise<Found | null> {
  const { title, artist, album, seconds } = song;
  // This one compares names literally, also the album.
  const exact = readTrack(await ask('get', { track_name: title, artist_name: artist, album_name: album, duration: seconds }, signal));
  if (exact?.instrumental) return { synced: '', plain: '' };
  if (exact?.synced) return { synced: exact.synced, plain: exact.plain };
  const others = await ask('search', { track_name: title, artist_name: leadArtist(artist) }, signal);
  const best = pick(song, (Array.isArray(others) ? others : []).flatMap((other) => readTrack(other) ?? []));
  return best?.synced || !exact?.plain ? best : { synced: '', plain: exact.plain };
}
