import { flushSync } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { source } from './live.svelte';

vi.mock('../context', () => ({ isPreview: () => false }));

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
});
