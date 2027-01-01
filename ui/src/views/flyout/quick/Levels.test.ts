import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { AudioState } from '$lib/types';
import Levels from './Levels.svelte';
import { System } from './system.svelte';

// Like Windows, which does not report a change on its own right away.
const audio = vi.hoisted((): AudioState => ({
  available: true, device: 'Speakers', volume: 0.5, muted: false, sessions: [],
  mic: { available: true, device: 'Headset', volume: 0.8, muted: false },
}));
vi.mock('$lib/ipc', async (original) => {
  const call = async (name: string, change: object) => {
    if (name === 'audio_set_master') Object.assign(audio, change);
    if (name === 'mic_set') Object.assign(audio.mic, change);
    return structuredClone(audio);
  };
  return { ...(await original<typeof import('$lib/ipc')>()), call, on: () => () => {} };
});

const press = async (label: string) => {
  document.querySelector<HTMLElement>(`[aria-label="${label}"]`)!.click();
  await new Promise((done) => setTimeout(done));
  flushSync();
};

let levels: ReturnType<typeof mount>;
beforeEach(async () => {
  app.settings = defaultSettings();
  setLanguage('en');
  levels = mount(Levels, { target: document.body, props: { system: new System(), hide: () => {} } });
  await vi.waitFor(() => {
    flushSync();
    expect(document.querySelectorAll('input')).toHaveLength(2);
  });
});
afterEach(() => unmount(levels));

it('shows a mute without waiting for a report of Windows', async () => {
  await press('Mute sound');
  await press('Mute microphone');
  expect([...document.querySelectorAll('button[aria-pressed]')].map((b) => [b.getAttribute('aria-label'), b.getAttribute('aria-pressed')])).toEqual([
    ['Unmute sound', 'true'],
    ['Unmute microphone', 'true'],
  ]);
});
