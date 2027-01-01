import { afterEach, describe, expect, it, vi } from 'vitest';
import type { AudioSession } from '$lib/types';
import { sortSessions, throttle, wheelVolume } from './volume';

const session = (name: string, active: boolean): AudioSession => ({ id: name, name, process: '', exe: '', volume: 1, muted: false, active });
afterEach(() => vi.useRealTimers());

describe('mixer', () => {
  it('puts playing programs first', () => {
    const { playing, quiet } = sortSessions([session('Zoom', true), session('Äther', true), session('B', false)], 'de');
    expect(playing.map((s) => s.name)).toEqual(['Äther', 'Zoom']);
    expect(quiet.map((s) => s.name)).toEqual(['B']);
  });
  it('steps with the wheel and stops at the ends', () => {
    expect(wheelVolume(0.5, -100)).toBe(0.52);
    expect(wheelVolume(0.99, -3)).toBe(1);
    expect(wheelVolume(0.01, 3)).toBe(0);
  });
  it('sends the first and the last value', () => {
    vi.useFakeTimers();
    const send = vi.fn();
    const set = throttle(send, 40);
    for (let i = 1; i <= 5; i++) set(i);
    expect(send.mock.calls).toEqual([[1]]);
    vi.advanceTimersByTime(200);
    expect(send.mock.calls).toEqual([[1], [5]]);
    set(6);
    expect(send).toHaveBeenLastCalledWith(6);
  });
});
