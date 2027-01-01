import { afterEach, describe, expect, it, vi } from 'vitest';
import { lastTab, pick, remember, step, TABS, tabsFor } from './tabs';

describe('tabsFor', () => {
  it('leaves out what is switched off', () => {
    expect(tabsFor((module) => module !== 'media' && module !== 'shelf', false)).toEqual(['sound', 'focus', 'tasks', 'clipboard']);
  });
  it('always has a tab', () => {
    expect(tabsFor(() => false, false)).toEqual(['tasks']);
  });
  it('puts a running call first', () => {
    expect(tabsFor(() => true, true)).toEqual(TABS);
  });
});

describe('pick', () => {
  it('returns to the last tab', () => {
    expect(pick(TABS, 'focus')).toBe('focus');
  });
  it('falls back to the first one when the last is gone or unknown', () => {
    expect(pick(['sound', 'tasks'], 'call')).toBe('sound');
    expect(pick(['sound', 'tasks'], '')).toBe('sound');
  });
});

describe('step', () => {
  const tabs = ['music', 'sound', 'tasks'] as const;
  it('goes round in a circle', () => {
    expect(step(tabs, 'tasks', 'ArrowDown')).toBe('music');
    expect(step(tabs, 'music', 'ArrowUp')).toBe('tasks');
    expect(step(tabs, 'music', 'ArrowRight')).toBe('sound');
  });
  it('jumps to both ends', () => {
    expect(step(tabs, 'sound', 'Home')).toBe('music');
    expect(step(tabs, 'sound', 'End')).toBe('tasks');
  });
  it('leaves other keys alone', () => {
    expect(step(tabs, 'sound', 'a')).toBeUndefined();
  });
});

describe('the last tab', () => {
  afterEach(() => vi.unstubAllGlobals());

  it('is remembered', () => {
    const items = new Map<string, string>();
    vi.stubGlobal('localStorage', { getItem: (k: string) => items.get(k) ?? null, setItem: (k: string, v: string) => items.set(k, v) });
    expect(lastTab()).toBe('');
    remember('tasks');
    expect(lastTab()).toBe('tasks');
  });
  it('is forgotten without an error when the storage is blocked', () => {
    const blocked = () => { throw new Error('blocked'); };
    vi.stubGlobal('localStorage', { getItem: blocked, setItem: blocked });
    expect(() => remember('tasks')).not.toThrow();
    expect(lastTab()).toBe('');
  });
});
