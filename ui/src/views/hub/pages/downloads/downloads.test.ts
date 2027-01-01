import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import rust from '../../../../../../crates/noble-core/src/downloads/problem.rs?raw';
import { toasts } from '$lib/components/toast.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Download, DownloadInfo } from '$lib/types';
import { hub, open } from '../../state/hub.svelte';
import { announceDownloads } from './announce';
import { duration } from './format';
import { findLink } from './link';
import LinkBar from './LinkBar.svelte';
import { problems } from './problems';
import { choices, converts, suggested } from './quality';
import Row from './Row.svelte';
import { downloads, look, reset } from './state.svelte';

const ipc = vi.hoisted(() => ({ call: vi.fn(), emit: (_: unknown) => {} }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<object>()),
  call: ipc.call,
  on: (_: string, handler: (list: unknown) => void) => ((ipc.emit = handler), () => {}),
}));

const download = (id: string, state: Download['state'], error = ''): Download => ({
  id, url: `https://a.example/${id}`, title: `Film ${id}`, quality: 'best', state, progress: 0, bytesPerSec: 0, etaSec: 0, path: '', error, startedAt: 0,
});

const video = (heights: number[], h264Heights: number[] = [], audioOnly = false): DownloadInfo => ({
  url: 'https://a.example/v', title: 'A', uploader: '', site: '', durationSec: 0, live: false, audioOnly, heights, h264Heights,
});

describe('findLink', () => {
  it.each([
    ['https://a.example/v?x=1&y=(2)', 'https://a.example/v?x=1&y=(2)'],
    ['Schau mal (https://a.example/v).', 'https://a.example/v'],
    ['„https://a.example/v“, sagt sie', 'https://a.example/v'],
    ['<a href="https://a.example/v">https://b.example</a>', 'https://a.example/v'],
    ['  a.example/v \n', 'https://a.example/v'],
    ['müller.example', 'https://müller.example'],
  ])('finds the link in %s', (text, link) => expect(findLink(text)).toBe(link));

  it.each(['', 'Katzen', 'Ende. Anfang', 'C:\\Videos\\a.mp4', 'file:///etc/passwd', 'javascript:alert(1)', '--exec=calc', 'https://', '1.5'])('finds none in %j', (text) =>
    expect(findLink(text)).toBeNull());
});

describe('quality', () => {
  const heights = (info: DownloadInfo, ffmpeg = true) => choices(info, ffmpeg).map((c) => c.height || c.quality);

  it('offers only what makes a difference', () => {
    expect(heights(video([2160, 1440, 1080, 720, 360]))).toEqual([2160, 1440, 1080, 720, 'audio']);
    expect(heights(video([1080, 480]))).toEqual([1080, 480, 'audio']);
    expect(heights(video([804, 536]))).toEqual([804, 536, 'audio']);
    expect(heights(video([360]))).toEqual([360, 'audio']);
  });
  it('promises nothing it does not know', () => {
    expect(heights(video([]))).toEqual(['best', 'audio']);
    expect(heights(video([1080, 360]), false)).toEqual(['best', 'audio']);
    expect(heights(video([], [], true))).toEqual(['audio']);
  });
  it('suggests the best one that needs no conversion', () => {
    const pick = (info: DownloadInfo, compatible: boolean) => suggested(info, choices(info, true), compatible).height;
    expect(pick(video([2160, 1080, 720], [1080, 720]), true)).toBe(1080);
    expect(pick(video([2160, 1080, 720], [1080, 720]), false)).toBe(2160);
    expect(pick(video([1080, 720]), true)).toBe(1080);
    expect(pick(video([1080, 360], [360]), true), 'not at the price of a tiny picture').toBe(1080);
    expect(pick(video([360], [360]), true)).toBe(360);
  });
  it('announces a conversion only when there will be one', () => {
    const info = video([2160, 1080], [1080]);
    const [best, hd, sound] = choices(info, true);
    expect([best!, hd!, sound!].map((c) => converts(info, c, true))).toEqual([true, false, false]);
    expect(converts(info, best!, false)).toBe(false);
  });
});

it('writes durations like a player does', () => {
  expect([0, 59.6, 252, 3753].map(duration)).toEqual(['0:00', '0:59', '4:12', '1:02:33']);
});

it('has a sentence for every code of the backend', () => {
  const codes = [...rust.matchAll(/^ {4}\("(\w+)", &\[/gm)].map((match) => match[1]!);
  expect(codes.length).toBeGreaterThan(10);
  for (const code of codes) expect(problems).toHaveProperty(code);
});

describe('look', () => {
  beforeEach(() => {
    reset();
    ipc.call.mockReset();
  });

  it('keeps only the answer to the last link', async () => {
    const answers: ((info: DownloadInfo) => void)[] = [];
    ipc.call.mockImplementation(() => new Promise((done) => answers.push(done)));
    const first = look('https://a.example/1');
    const second = look('https://a.example/2');
    answers[1]!({ ...video([]), title: 'second' });
    answers[0]!({ ...video([]), title: 'first' });
    await Promise.all([first, second]);
    expect(downloads).toMatchObject({ phase: 'ready', info: { title: 'second' } });
  });
  it('forgets the answer when the link is gone', async () => {
    ipc.call.mockResolvedValue(video([]));
    const looking = look('https://a.example/1');
    reset();
    await looking;
    expect(downloads).toMatchObject({ phase: 'idle', link: '', info: null });
  });
  it('explains why there is nothing to download', async () => {
    await look('Katzen');
    expect(downloads).toMatchObject({ phase: 'failed', problem: 'link', link: 'Katzen' });
    expect(ipc.call).not.toHaveBeenCalled();
    ipc.call.mockResolvedValue({ ...video([]), live: true });
    await look('https://a.example/1');
    expect(downloads).toMatchObject({ phase: 'failed', problem: 'live', info: null });
  });
});

describe('the field for the link', () => {
  let bar: ReturnType<typeof mount>;
  let input: HTMLInputElement;
  beforeEach(() => {
    reset();
    ipc.call.mockReset().mockResolvedValue({ ...video([]), title: 'old' });
    bar = mount(LinkBar, { target: document.body });
    input = document.querySelector('input')!;
  });
  afterEach(() => unmount(bar));

  function type(text: string): void {
    input.value = text;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
  }
  function paste(text: string, from: number, to = from): boolean {
    input.setSelectionRange(from, to);
    const event = Object.assign(new Event('paste', { bubbles: true, cancelable: true }), { clipboardData: { getData: () => text } });
    input.dispatchEvent(event);
    return event.defaultPrevented;
  }
  const submit = () => [...document.querySelectorAll('button')].find((b) => b.type === 'submit');

  it('drops the old video when the link changes', async () => {
    await look('https://a.example/1');
    flushSync();
    expect(submit()).toBeUndefined();
    type('https://a.example/12');
    expect(downloads).toMatchObject({ phase: 'idle', info: null, link: 'https://a.example/12' });
    expect(submit()).toBeDefined();
  });
  it('ignores the answer to a link that has changed meanwhile', async () => {
    const looking = look('https://a.example/1');
    type('https://a.example/12');
    await looking;
    expect(downloads).toMatchObject({ phase: 'idle', info: null, link: 'https://a.example/12' });
  });
  it('takes a pasted link instead of the old one, wherever the cursor is', async () => {
    await look('https://a.example/1');
    flushSync();
    expect(paste('Schau: https://b.example/2', input.value.length)).toBe(true);
    expect(downloads.link).toBe('https://b.example/2');
    expect(ipc.call).toHaveBeenLastCalledWith('dl_probe', { url: 'https://b.example/2' });
  });
  it('adds a part of a link where the cursor is', async () => {
    type('https://a.example/');
    expect(paste('watch?v=1', input.value.length)).toBe(false);
    expect(ipc.call).not.toHaveBeenCalled();
    expect(paste('a.example/v', 0, input.value.length)).toBe(true);
    expect(downloads.link).toBe('https://a.example/v');
  });
});

describe('announceDownloads', () => {
  beforeEach(() => {
    toasts.length = 0;
    setLanguage('de');
    announceDownloads();
  });
  afterEach(() => open('looks'));

  it('says on the other pages that a download is over', () => {
    open('notes');
    ipc.emit([download('1', 'running'), download('2', 'converting'), download('3', 'waiting'), download('4', 'done')]);
    expect(toasts).toEqual([]);
    const after = [download('1', 'done'), download('2', 'failed', 'offline'), download('3', 'cancelled'), download('4', 'done')];
    ipc.emit(after);
    ipc.emit(after);
    expect(toasts.map(({ text, tone }) => [text, tone])).toEqual([
      ['Fertig heruntergeladen: Film 1', 'info'],
      ['Der Download hat nicht geklappt: Film 2', 'error'],
    ]);
    toasts[0]!.action!.run();
    expect(hub.page).toBe('downloads');
  });
  it('says nothing where the list is in sight', () => {
    open('downloads');
    ipc.emit([download('1', 'running')]);
    ipc.emit([download('1', 'done')]);
    expect(toasts).toEqual([]);
  });
});

it('offers what was interrupted once more', async () => {
  setLanguage('de');
  const row = mount(Row, { target: document.body, props: { item: download('1', 'failed', 'interrupted') } });
  const { textContent } = document.querySelector('li')!;
  expect(textContent).toContain('Unterbrochen');
  expect(textContent).toContain('Nochmal versuchen');
  expect(textContent).not.toContain('yt-dlp meldet');
  await unmount(row);
});
