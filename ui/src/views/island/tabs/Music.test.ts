import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import type { Song } from '$lib/media/player.svelte';
import { app } from '$lib/state/app.svelte';
import Music from './Music.svelte';

const seek = vi.fn(async (_: number) => {});
const media = { available: true, title: 'Nachtzug', artist: '', album: '', app: '', playing: true, positionMs: 0, durationMs: 213_000, art: '', at: 0 };
const song = { media, status: 'ready', lyrics: { status: 'none', lines: [], plain: '' }, position: 77_000, line: -1, seek } satisfies Song;
let tab: Record<string, unknown>;

beforeEach(() => {
  app.settings = defaultSettings();
  seek.mockClear();
  tab = mount(Music, { target: document.body, props: { song } });
  flushSync();
});
afterEach(() => unmount(tab));

const slider = () => document.querySelector<HTMLInputElement>('input[type="range"]')!;
function tell(type: string, value?: number): void {
  if (value !== undefined) slider().value = String(value);
  slider().dispatchEvent(new Event(type, { bubbles: true }));
  flushSync();
}

it('seeks once, when the handle is let go', () => {
  for (const place of [90_000, 120_000, 151_000]) tell('input', place);
  expect(slider().valueAsNumber).toBe(151_000);
  expect(seek).not.toHaveBeenCalled();
  tell('change');
  expect(seek.mock.calls).toEqual([[151_000]]);
});

it('goes on with the song when the handle returns to its old place', () => {
  tell('input', 120_000);
  // The browser sends no change event then.
  tell('lostpointercapture');
  expect(slider().valueAsNumber).toBe(77_000);
  expect(seek).not.toHaveBeenCalled();
});

it('says the place in minutes', () => {
  expect(slider().getAttribute('aria-valuetext')).toMatch(/^1:17 (von|of) 3:33$/);
});
