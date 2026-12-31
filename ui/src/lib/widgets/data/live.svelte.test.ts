import { flushSync } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { app, enabled } from '../../state/app.svelte';
import type { Settings } from '../../types';
import { source } from './live.svelte';
import { useSeconds } from './now.svelte';

vi.mock('../context', () => ({ isPreview: () => false }));

/** Like a broadcast of the backend: always a new object, whatever has changed. */
function broadcast(media: boolean, more: Partial<Settings> = {}): void {
  app.settings = { modules: { media }, ...more } as Settings;
  flushSync();
}

/** Runs the hook like a component would and returns its value and its cleanup. */
function mount<T>(hook: () => T): { live: T; unmount: () => void } {
  let live!: T;
  const unmount = $effect.root(() => {
    live = hook();
  });
  flushSync();
  return { live, unmount };
}

describe('source', () => {
  it('subscribes once for many users and stops after the last', async () => {
    const off = vi.fn();
    const listen = vi.fn(() => off);
    const load = vi.fn(async () => 1);
    const use = source({ initial: 0, load, listen, sample: () => 9 });
    const a = mount(use);
    const b = mount(use);
    await Promise.resolve();
    expect(listen).toHaveBeenCalledTimes(1);
    expect(load).toHaveBeenCalledTimes(1);
    expect(b.live.value).toBe(1);
    expect(b.live.status).toBe('ready');
    a.unmount();
    expect(off).not.toHaveBeenCalled();
    b.unmount();
    expect(off).toHaveBeenCalledTimes(1);
    mount(use).unmount();
    expect(listen).toHaveBeenCalledTimes(2);
  });

  it('does not let a slow answer overwrite a newer event', async () => {
    let answer!: (n: number) => void;
    let push!: (n: number) => void;
    const use = source({
      initial: 0, sample: () => 0,
      load: () => new Promise<number>((r) => (answer = r)),
      listen: (set) => ((push = set), () => {}),
    });
    const { live, unmount } = mount(use);
    push(5);
    answer(1);
    await Promise.resolve();
    expect(live.value).toBe(5);
    unmount();
  });

  it('reports an error only while there is nothing to show', async () => {
    const load = vi.fn().mockRejectedValueOnce(new Error('no device')).mockResolvedValueOnce(3).mockRejectedValueOnce(new Error('gone'));
    const { live, unmount } = mount(source({ initial: 0, load, sample: () => 0 }));
    await vi.waitFor(() => expect(live.status).toBe('error'));
    expect(live.error).toBe('no device');
    live.reload();
    await vi.waitFor(() => expect(live.value).toBe(3));
    live.reload();
    await vi.waitFor(() => expect(live.error).toBe('gone'));
    expect(live.status).toBe('ready');
    unmount();
  });

  it('ignores settings that do not switch it', async () => {
    broadcast(true);
    const off = vi.fn();
    const listen = vi.fn(() => off);
    const load = vi.fn(async () => 1);
    const { live, unmount } = mount(() => source({ initial: 0, load, listen, sample: () => 0 })(() => enabled('media')));
    await vi.waitFor(() => expect(live.value).toBe(1));
    for (let i = 0; i < 20; i++) broadcast(true, { language: i % 2 ? 'de' : 'en' });
    expect(load).toHaveBeenCalledTimes(1);
    expect(listen).toHaveBeenCalledTimes(1);
    expect(off).not.toHaveBeenCalled();
    unmount();
  });

  it('stops with its module and loads again once it is back', async () => {
    broadcast(true);
    let answer!: (n: number) => void;
    const off = vi.fn();
    const load = vi.fn(() => new Promise<number>((r) => (answer = r)));
    const { live, unmount } = mount(() => source({ initial: 0, load, listen: () => off, sample: () => 0 })(() => enabled('media')));
    const late = answer;
    broadcast(false);
    expect(off).toHaveBeenCalledTimes(1);
    broadcast(true);
    expect(load).toHaveBeenCalledTimes(2);
    answer(2);
    await vi.waitFor(() => expect(live.value).toBe(2));
    late(1);
    await Promise.resolve();
    expect(live.value).toBe(2);
    unmount();
  });
});

it('keeps the clock running through settings that do not switch it', () => {
  broadcast(true);
  const listen = vi.spyOn(document, 'addEventListener');
  const { unmount } = mount(() => useSeconds(() => enabled('media')));
  const ticks = () => listen.mock.calls.filter(([type]) => type === 'visibilitychange').length;
  expect(ticks()).toBe(1);
  for (let i = 0; i < 5; i++) broadcast(true);
  expect(ticks()).toBe(1);
  unmount();
});
