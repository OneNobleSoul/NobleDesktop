import { beforeEach, describe, expect, it, vi } from 'vitest';
import { defaultSettings } from '../defaults';
import type { DeepPartial } from '../ipc';
import type { Settings } from '../types';
import { mergePatch } from '../util/merge';

const backend = vi.hoisted(() => ({ call: vi.fn(), tell: undefined as ((settings: unknown) => void) | undefined }));
vi.mock('../ipc', () => ({
  call: backend.call,
  on: (event: string, handler: (settings: unknown) => void) => {
    if (event === 'settings') backend.tell = handler;
    return () => {};
  },
}));

/** What the backend has stored, and the saves it has not answered yet. */
let stored: Settings;
let answers: { patch: DeepPartial<Settings>; ok: () => void; fail: (reason: string) => void }[];
let reads: number;
let readable: boolean;

/** Another window or the backend changes something. */
function change(patch: DeepPartial<Settings>): void {
  stored = mergePatch(stored, patch);
  backend.tell!(structuredClone(stored));
}
const size = (iconSize: number): DeepPartial<Settings> => ({ appearance: { dock: { iconSize } } });

let state: typeof import('./app.svelte');
let toasts: typeof import('../components/toast.svelte').toasts;

beforeEach(async () => {
  vi.useFakeTimers({ now: 1_000_000 });
  vi.resetModules();
  vi.spyOn(console, 'error').mockImplementation(() => {});
  stored = defaultSettings();
  answers = [];
  reads = 0;
  readable = true;
  backend.call.mockImplementation((command: string, args?: { patch: DeepPartial<Settings> }) => {
    if (command === 'get_env') return Promise.resolve({ monitors: [] });
    if (command === 'get_settings') {
      reads++;
      return readable ? Promise.resolve(structuredClone(stored)) : Promise.reject(new Error('locked'));
    }
    return new Promise((resolve, reject) => {
      const { patch } = args!;
      answers.push({
        patch,
        ok: () => {
          // Like in the backend: everyone hears of the change before the answer arrives.
          change(patch);
          resolve(structuredClone(stored));
        },
        fail: (reason) => reject(new Error(reason)),
      });
    });
  });
  state = await import('./app.svelte');
  ({ toasts } = await import('../components/toast.svelte'));
  await state.initApp();
  reads = 0;
});

describe('patch', () => {
  it('sends one save at a time and collects what changes meanwhile', async () => {
    state.patch(size(50));
    await vi.advanceTimersByTimeAsync(60);
    for (const n of [51, 52, 53]) {
      state.patch(size(n));
      await vi.advanceTimersByTimeAsync(60);
    }
    expect(answers.map((a) => a.patch)).toEqual([size(50)]);
    answers[0]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(answers.map((a) => a.patch)).toEqual([size(50), size(53)]);
    expect(state.app.settings.appearance.dock.iconSize).toBe(53);
    answers[1]!.ok();
    await vi.advanceTimersByTimeAsync(500);
    expect(answers).toHaveLength(2);
    expect(state.app.settings).toEqual(stored);
  });

  it('fetches what another window changed during an own save, once', async () => {
    state.patch(size(50));
    await vi.advanceTimersByTimeAsync(60);
    change({ language: 'en' });
    change({ weather: { label: 'Kiel' } });
    expect(state.app.settings.language).not.toBe('en');
    answers[0]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(reads).toBe(1);
    expect(state.app.settings).toEqual(stored);
    expect(state.app.settings).toMatchObject({ language: 'en', weather: { label: 'Kiel' }, appearance: { dock: { iconSize: 50 } } });
    change({ language: 'de' });
    expect(state.app.settings.language).toBe('de');
    expect(reads).toBe(1);
  });

  it('reads again when something changes while it reads', async () => {
    state.patch(size(50));
    await vi.advanceTimersByTimeAsync(60);
    const read = backend.call.getMockImplementation()!;
    backend.call.mockImplementationOnce((command: string) => {
      const old = read(command);
      change({ language: 'en' });
      return old;
    });
    answers[0]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(reads).toBe(2);
    expect(state.app.settings).toEqual(stored);
  });

  it('keeps a change that is made while the answer is on its way', async () => {
    state.patch(size(50));
    await vi.advanceTimersByTimeAsync(60);
    answers[0]!.ok();
    state.patch(size(60));
    await vi.advanceTimersByTimeAsync(60);
    expect(state.app.settings.appearance.dock.iconSize).toBe(60);
    answers[1]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(stored.appearance.dock.iconSize).toBe(60);
    expect(state.app.settings).toEqual(stored);
  });
});

describe('flushSettings', () => {
  it('waits for the running save and for everything queued before the call', async () => {
    const done = vi.fn();
    state.patch(size(50));
    void state.flushSettings();
    await vi.advanceTimersByTimeAsync(0);
    state.patch({ language: 'en' });
    void state.flushSettings().then(done);
    answers[0]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(answers[1]!.patch).toEqual({ language: 'en' });
    expect(done).not.toHaveBeenCalled();
    answers[1]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(done).toHaveBeenCalled();
  });

  it('waits for a running save even when nothing is queued', async () => {
    const done = vi.fn();
    state.patch(size(50));
    await vi.advanceTimersByTimeAsync(60);
    void state.flushSettings().then(done);
    await vi.advanceTimersByTimeAsync(100);
    expect(done).not.toHaveBeenCalled();
    answers[0]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(done).toHaveBeenCalled();
  });
});

describe('a failed save', () => {
  it('says so and shows what is stored', async () => {
    const before = stored.appearance.dock.iconSize;
    state.patch(size(77));
    await vi.advanceTimersByTimeAsync(60);
    answers[0]!.fail('disk full');
    await vi.advanceTimersByTimeAsync(0);
    expect(state.app.settings.appearance.dock.iconSize).toBe(before);
    expect(toasts).toHaveLength(1);
    expect(toasts[0]).toMatchObject({ tone: 'error', text: expect.stringContaining('disk full') });
  });

  it('is reported once while a slider is dragged, and again later', async () => {
    for (let i = 0; i < 10; i++) {
      state.patch(size(50 + i));
      await vi.advanceTimersByTimeAsync(60);
      answers[i]!.fail('disk full');
      await vi.advanceTimersByTimeAsync(0);
    }
    expect(toasts).toHaveLength(1);
    await vi.advanceTimersByTimeAsync(10_000);
    expect(toasts).toHaveLength(0);
    state.patch(size(70));
    await vi.advanceTimersByTimeAsync(60);
    answers[10]!.fail('disk full');
    await vi.advanceTimersByTimeAsync(0);
    expect(toasts).toHaveLength(1);
  });

  it('does not stop later saves, even when the settings cannot be read either', async () => {
    readable = false;
    state.patch(size(77));
    const flushed = state.flushSettings();
    await vi.advanceTimersByTimeAsync(0);
    answers[0]!.fail('locked');
    await expect(flushed).resolves.toBeUndefined();
    readable = true;
    state.patch({ language: 'en' });
    await vi.advanceTimersByTimeAsync(60);
    answers[1]!.ok();
    await vi.advanceTimersByTimeAsync(0);
    expect(state.app.settings).toEqual(stored);
    expect(stored.language).toBe('en');
  });
});
