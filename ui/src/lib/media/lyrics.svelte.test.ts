import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { flushSync } from 'svelte';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import type { MediaState } from '$lib/types';
import { parseLrc } from './lrc';
import { pick } from './lrclib';
import { lineAt, loadLyrics, useLyrics, type Lyrics } from './lyrics.svelte';
import { cleanArtist, cleanTitle, leadArtist, songOf, type Song } from './song';

vi.mock('$lib/ipc', async (original) => ({ ...(await original<typeof import('$lib/ipc')>()), isTauri: true }));
vi.mock('$lib/widgets/context', () => ({ isPreview: () => false }));

describe('parseLrc', () => {
  it('reads times in all common forms', () => {
    expect(parseLrc('[00:12]a\n[00:13.5]b\n[00:14.25]c\n[00:15.125]d\n[01:00:00.00]e').map((l) => l.at)).toEqual([12_000, 13_500, 14_250, 15_125, 3_600_000]);
  });
  it('repeats a line for each of its times, in the right order', () => {
    expect(parseLrc('[00:40.00][00:10.00]Chorus\r\n[00:20.00]Verse')).toEqual([
      { at: 10_000, text: 'Chorus' }, { at: 20_000, text: 'Verse' }, { at: 40_000, text: 'Chorus' },
    ]);
  });
  it('shifts everything by the offset, wherever it stands', () => {
    expect(parseLrc('[00:01.00]a\n[00:03.00]b\n[offset:+1500]').map((l) => l.at)).toEqual([0, 1500]);
    expect(parseLrc('[offset:-500]\n[00:01.00]a')[0]?.at).toBe(1500);
  });
  it('keeps one empty line as a pause and drops the ones at the start', () => {
    expect(parseLrc('[00:01.00]\n[00:02.00]a\n[00:05.00]\n[00:06.00] \n[00:09.00]b').map((l) => l.text)).toEqual(['a', '', 'b']);
  });
  it('joins voices that start together', () => {
    expect(parseLrc('[00:01.00]one\n[00:01.00]two\n[00:01.00]one')).toEqual([{ at: 1000, text: 'one / two' }]);
  });
  it('skips what it cannot read', () => {
    const broken = '\uFEFF[ti:Song]\n[ar:Someone]\nno time\n[00:75.00]bad seconds\n[xx:10]x\n[00:05.00\n[]\n[00:07.00]good <00:07.50>words\u0000';
    expect(parseLrc(broken)).toHaveLength(1);
    expect(parseLrc(broken)[0]?.text).toContain('good words');
    expect(parseLrc('')).toEqual([]);
    expect(parseLrc(`[00:01.00]${'x'.repeat(5000)}`)[0]?.text).toHaveLength(300);
  });
});

it('finds the line of a moment', () => {
  const lines = [{ at: 1000, text: 'a' }, { at: 2000, text: 'b' }];
  expect([0, 1000, 1999, 9000].map((ms) => lineAt(lines, ms))).toEqual([-1, 0, 0, 1]);
});

describe('names of songs', () => {
  it.each([
    ['Harbour Lights (Remastered 2011)', 'Harbour Lights'],
    ['Harbour Lights - 2011 Remaster', 'Harbour Lights'],
    ['Harbour Lights (feat. Ada) [Official Video]', 'Harbour Lights'],
    ['Harbour Lights ft. Ada', 'Harbour Lights'],
    ['Harbour Lights - Radio Edit - YouTube', 'Harbour Lights'],
    ['(Take Me) Home Again', '(Take Me) Home Again'],
    ['Harbour Lights (Live in Bergen)', 'Harbour Lights (Live in Bergen)'],
    ['Videotape', 'Videotape'],
    ['Official Video', 'Official Video'],
  ])('%s', (given, clean) => expect(cleanTitle(given)).toBe(clean));

  it('turns channels into artists', () => {
    expect(['Paper Boats - Topic', 'PaperBoatsVEVO', 'Paper Boats Official', 'Paper Boats feat. Ada'].map(cleanArtist)).toEqual(Array(4).fill('Paper Boats'));
    expect(['A, B & C', 'Salt & Pine', 'Little Feat'].map(leadArtist)).toEqual(['A', 'Salt', 'Little Feat']);
  });
});

const playing = (part: Partial<MediaState>): MediaState => ({ available: true, title: 'Harbour Lights', artist: 'Paper Boats', album: '', app: 'Spotify', playing: true, positionMs: 0, durationMs: 200_000, art: '', ...part });

describe('songOf', () => {
  it('takes players at their word', () => {
    expect(songOf(playing({ album: 'Shore' }))).toEqual({ title: 'Harbour Lights', artist: 'Paper Boats', album: 'Shore', seconds: 200 });
    expect(songOf(playing({ title: 'Paper Boats - Harbour Lights' }))?.title).toBe('Harbour Lights');
    expect(songOf(playing({ title: 'Paper Boats - Harbour Lights.mp3', artist: '' }))).toMatchObject({ title: 'Harbour Lights', artist: 'Paper Boats' });
    expect(songOf(playing({ title: 'Harbour Lights - Live in Bergen' }))).toMatchObject({ title: 'Harbour Lights - Live in Bergen', artist: 'Paper Boats' });
  });
  it('reads the titles of music videos', () => {
    const app = 'Google Chrome';
    expect(songOf(playing({ app, title: '(3) Paper Boats – Harbour Lights (Official Video) - YouTube', artist: 'Some Label' }))).toMatchObject({ title: 'Harbour Lights', artist: 'Paper Boats' });
    expect(songOf(playing({ app, artist: 'PaperBoatsVEVO' }))?.artist).toBe('Paper Boats');
  });
  it('does not pass on what is no song', () => {
    expect(songOf(playing({ app: 'Microsoft Edge', title: 'My holiday in the garden', artist: 'Family Channel' }))).toBeNull();
    expect(songOf(playing({ durationMs: 3600_000 }))).toBeNull();
    expect(songOf(playing({ durationMs: 8000 }))).toBeNull();
    expect(songOf(playing({ artist: '' }))).toBeNull();
    expect(songOf(playing({ available: false }))).toBeNull();
    expect(songOf(playing({ durationMs: 0 }))?.seconds).toBe(0);
  });
});

const song: Song = { title: 'Harbour Lights', artist: 'Paper Boats, Ada', album: '', seconds: 200 };
const track = (part: object) => ({ title: 'Harbour Lights', artist: 'Paper Boats', seconds: 200, instrumental: false, synced: '', plain: '', ...part });

describe('pick', () => {
  it('prefers a text with times, but only from the same recording', () => {
    expect(pick(song, [track({ plain: 'p' }), track({ synced: 's', seconds: 202 })])?.synced).toBe('s');
    expect(pick(song, [track({ synced: 's', plain: 'p', seconds: 260 })])).toEqual({ synced: '', plain: 'p' });
  });
  it('ignores other songs and artists', () => {
    expect(pick(song, [track({ title: 'Harbour', synced: 's' }), track({ artist: 'Someone', synced: 's' })])).toBeNull();
    expect(pick(song, [track({ title: 'Harbour Lights - Remastered 2020', synced: 's' })])?.synced).toBe('s');
  });
});

describe('asking the service', () => {
  const answer = (body: unknown, status = 200, headers = {}) => new Response(JSON.stringify(body), { status, headers });
  const found = { trackName: 'Harbour Lights', artistName: 'Paper Boats', duration: 200, instrumental: false, plainLyrics: 'plain', syncedLyrics: '[00:01.00]<b>line</b>' };
  let fetched: ReturnType<typeof vi.fn<(url: string, init: RequestInit) => Promise<Response>>>;
  const load = async (wanted = song) => {
    const lyrics = loadLyrics(wanted, new AbortController().signal);
    lyrics.catch(() => {});
    await vi.advanceTimersByTimeAsync(5000);
    return lyrics;
  };

  beforeEach(() => {
    localStorage.clear();
    vi.useFakeTimers();
    fetched = vi.fn();
    vi.stubGlobal('fetch', fetched);
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('asks once, says who it is and remembers the answer', async () => {
    fetched.mockImplementation(async () => answer(found));
    expect(await load()).toEqual({ status: 'ready', lines: [{ at: 1000, text: '<b>line</b>' }], plain: 'plain' });
    expect((await load()).status).toBe('ready');
    expect(fetched).toHaveBeenCalledTimes(1);
    const [url, init] = fetched.mock.calls[0]!;
    expect(url).toBe('https://lrclib.net/api/get?track_name=Harbour+Lights&artist_name=Paper+Boats%2C+Ada&duration=200');
    expect(Object.keys(init.headers!)).toEqual(['Lrclib-Client']);
  });
  it('searches when the exact name is unknown, and remembers that there is nothing', async () => {
    fetched.mockImplementation(async (url) => (url.includes('/get?') ? answer({}, 404) : answer([null, 7, { trackName: 5 }])));
    expect((await load()).status).toBe('none');
    expect((await load()).status).toBe('none');
    expect(fetched.mock.calls.map(([url]) => new URL(url).pathname)).toEqual(['/api/get', '/api/search']);
    expect(fetched.mock.calls[1]![0]).toContain('artist_name=Paper+Boats');
  });
  it('waits for a busy service once', async () => {
    fetched.mockResolvedValueOnce(answer({}, 503, { 'Retry-After': '1' })).mockResolvedValueOnce(answer(found));
    expect((await load()).status).toBe('ready');
    fetched.mockImplementation(async () => answer({}, 503));
    await expect(load({ ...song, title: 'Other' })).rejects.toThrow('503');
    expect(fetched).toHaveBeenCalledTimes(4);
  });
  it('asks nothing offline or when the song is skipped at once', async () => {
    const skipped = new AbortController();
    const pending = loadLyrics(song, skipped.signal);
    skipped.abort();
    await expect(pending).rejects.toThrow();
    vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
    await expect(load()).rejects.toThrow('offline');
    expect(fetched).not.toHaveBeenCalled();
  });
  it('survives a damaged storage', async () => {
    fetched.mockImplementation(async () => answer(found));
    localStorage.setItem('noble.lyrics', '[{"key":1},null,"x"');
    expect((await load()).status).toBe('ready');
    localStorage.setItem('noble.lyrics', '[{"key":1},null,"x"]');
    expect((await load()).status).toBe('ready');
  });

  it('follows the player from song to song', async () => {
    app.settings = { ...defaultSettings(), modules: { ...defaultSettings().modules, lyrics: true } };
    fetched.mockImplementation(async (url, init) => {
      if (url.includes('Slow')) return new Promise((_, fail) => init.signal!.addEventListener('abort', () => fail(new Error('aborted'))));
      if (url.includes('Broken')) throw new TypeError('no network');
      return answer(found);
    });
    let media = $state.raw(playing({}));
    let shown!: { readonly value: Lyrics };
    const stop = $effect.root(() => void (shown = useLyrics(() => media)));
    const status = (wanted: Lyrics['status']) => vi.waitFor(() => (flushSync(), expect(shown.value.status).toBe(wanted)), { timeout: 5000 });
    await status('loading');
    await status('ready');
    media = playing({ positionMs: 5000 });
    flushSync();
    expect(fetched).toHaveBeenCalledTimes(1);

    media = playing({ title: 'Slow' });
    await status('loading');
    await vi.waitFor(() => expect(fetched).toHaveBeenCalledTimes(2), { timeout: 5000 });
    media = playing({ title: 'Broken' });
    await status('error');
    expect(fetched.mock.calls[1]![1].signal!.aborted).toBe(true);

    media = playing({ available: false });
    await status('idle');
    app.settings.modules.lyrics = false;
    await status('off');
    expect(localStorage.getItem('noble.lyrics')).toBeNull();
    stop();
  });
});
