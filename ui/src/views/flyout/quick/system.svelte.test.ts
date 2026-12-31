import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { QuickState } from '$lib/types';

const call = vi.hoisted(() => vi.fn());
vi.mock('$lib/ipc', () => ({ call, on: () => () => {} }));

const pc = (wifi: boolean, level = 0.5): QuickState => ({
  wifi: { available: true, on: wifi, name: wifi ? 'Home' : '' }, bluetooth: { available: false, on: false }, brightness: { available: true, level },
});
/** What the PC says, and the switches it has not answered yet. */
let state: QuickState;
let answers: { ok: () => void; fail: (reason: string) => void }[];
let toasts: { text: string }[];
let System: typeof import('./system.svelte').System;
const settle = () => vi.advanceTimersByTimeAsync(0);
const asked = (command: string) => call.mock.calls.filter(([c]) => c === command).length;

beforeEach(async () => {
  vi.useFakeTimers();
  vi.resetModules();
  vi.stubGlobal('document', { hidden: false });
  state = pc(true);
  answers = [];
  call.mockReset().mockImplementation((command: string) =>
    command === 'quick_state' ? Promise.resolve(structuredClone(state)) : new Promise<void>((ok, no) => answers.push({ ok, fail: (reason) => no(new Error(reason)) })),
  );
  ({ System } = await import('./system.svelte'));
  ({ toasts } = await import('$lib/components/toast.svelte'));
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe('System', () => {
  it('asks every three seconds, only while it is watched and seen', async () => {
    const system = new System();
    const stop = $effect.root(() => {
      $effect(() => system.watch());
    });
    flushSync();
    await vi.advanceTimersByTimeAsync(6500);
    flushSync();
    expect(asked('quick_state')).toBe(3);
    vi.stubGlobal('document', { hidden: true });
    await vi.advanceTimersByTimeAsync(9000);
    expect(asked('quick_state')).toBe(3);
    stop();
    vi.stubGlobal('document', { hidden: false });
    await vi.advanceTimersByTimeAsync(9000);
    expect(asked('quick_state')).toBe(3);
  });

  it('shows a switch at once and keeps it while an older answer arrives', async () => {
    const system = new System();
    await system.refresh();
    const done = system.switchRadio('wifi', false);
    expect(system.wifi.on).toBe(false);
    expect(system.busy('wifi')).toBe(true);
    await system.refresh();
    expect(system.wifi.on).toBe(false);
    state = pc(false);
    answers[0]!.ok();
    await done;
    expect([system.wifi.on, system.busy('wifi')]).toEqual([false, false]);
  });

  it('switches one after another, and the last click wins', async () => {
    const system = new System();
    await system.refresh();
    const seen = () => [system.wifi.on, system.busy('wifi')];
    const done = system.switchRadio('wifi', false);
    void system.switchRadio('wifi', true);
    expect(seen()).toEqual([true, true]);
    expect(asked('radio_set')).toBe(1);
    state = pc(false);
    answers[0]!.ok();
    await settle();
    expect(seen()).toEqual([true, true]);
    expect(call.mock.calls.filter(([c]) => c === 'radio_set').map(([, args]) => args.on)).toEqual([false, true]);
    state = pc(true);
    answers[1]!.ok();
    await done;
    expect(seen()).toEqual([true, false]);
  });

  it('sends nothing more when the last click is what was sent', async () => {
    const system = new System();
    await system.refresh();
    const done = system.switchRadio('wifi', false);
    void system.switchRadio('wifi', true);
    void system.switchRadio('wifi', false);
    state = pc(false);
    answers[0]!.ok();
    await done;
    expect([system.wifi.on, system.busy('wifi'), asked('radio_set')]).toEqual([false, false, 1]);
  });

  it('shows the answer to a switch although a newer question is still open', async () => {
    const system = new System();
    await system.refresh();
    const questions: ((state: QuickState) => void)[] = [];
    call.mockImplementation((command: string) => (command === 'quick_state' ? new Promise((answer) => questions.push(answer)) : Promise.resolve()));
    const done = system.switchRadio('wifi', false);
    await settle();
    void system.refresh();
    questions[0]!(pc(false));
    await done;
    expect(system.wifi.on).toBe(false);
  });

  it('goes back when Windows refuses, and says so', async () => {
    const system = new System();
    await system.refresh();
    const done = system.switchRadio('wifi', false);
    answers[0]!.fail('Windows does not let apps switch radios');
    await done;
    expect(system.wifi.on).toBe(true);
    expect(toasts).toHaveLength(1);
  });

  it('reports a screen that refuses only once per series', async () => {
    const system = new System();
    await system.refresh();
    for (const level of [0.4, 0.3, 0.2]) {
      const done = system.setBrightness(level);
      expect(system.brightness.level).toBe(level);
      answers.shift()!.fail('no screen lets apps change its brightness');
      await done;
    }
    expect(toasts).toHaveLength(1);
  });

  it('leaves out what a PC cannot tell instead of waiting forever', async () => {
    call.mockRejectedValue(new Error('broken'));
    const system = new System();
    await system.refresh();
    await settle();
    expect([system.known, system.wifi.available, system.brightness.available]).toEqual([true, false, false]);
    expect(toasts).toHaveLength(1);
  });

  it('opens again with what it knew before', async () => {
    await new System().refresh();
    expect(new System().wifi.name).toBe('Home');
  });
});
