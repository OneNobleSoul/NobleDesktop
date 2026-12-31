import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { AppNotification } from '$lib/types';
import { freshNotifications, Notes, type Note } from './notes.svelte';

const note = (subject: string, text = ''): Note => ({ kind: 'message', subject, title: subject, text, picture: '' });

describe('Notes', () => {
  let notes: Notes;
  const shown = () => notes.current?.subject;

  beforeEach(() => {
    vi.useFakeTimers();
    notes = new Notes();
  });
  afterEach(() => {
    notes.clear();
    vi.useRealTimers();
  });

  it('shows one after another, each for five seconds', () => {
    notes.add(note('a'));
    notes.add(note('b'));
    vi.advanceTimersByTime(4999);
    expect(shown()).toBe('a');
    vi.advanceTimersByTime(1);
    expect(shown()).toBe('b');
    vi.advanceTimersByTime(5000);
    expect(shown()).toBeUndefined();
  });
  it('replaces what is on show and gives it new time', () => {
    notes.add(note('a', '1'));
    vi.advanceTimersByTime(4000);
    notes.add(note('a', '2'));
    vi.advanceTimersByTime(4000);
    expect(notes.current?.text).toBe('2');
  });
  it('keeps the latest state of a subject that is waiting', () => {
    notes.add(note('a'));
    notes.add(note('b', '1'));
    notes.add(note('b', '2'));
    notes.next();
    expect(notes.current?.text).toBe('2');
    notes.next();
    expect(shown()).toBeUndefined();
  });
  it('drops the oldest ones of a flood', () => {
    for (const subject of ['a', 'b', 'c', 'd', 'e', 'f']) notes.add(note(subject));
    const seen: (string | undefined)[] = [];
    for (; notes.current; notes.next()) seen.push(shown());
    expect(seen).toEqual(['a', 'd', 'e', 'f']);
  });
  it('stays long enough to be clicked, but is never cut short', () => {
    notes.add(note('a'));
    notes.hold();
    vi.advanceTimersByTime(4500);
    expect(shown()).toBe('a');
    notes.hold();
    vi.advanceTimersByTime(2999);
    expect(shown()).toBe('a');
    vi.advanceTimersByTime(1);
    expect(shown()).toBeUndefined();
  });
  it('holds nothing while nothing is on show', () => {
    notes.hold();
    expect(vi.getTimerCount()).toBe(0);
  });
});

describe('freshNotifications', () => {
  const item = (id: number, at: number, app = 'Mail'): AppNotification => ({ id, app, title: '', text: '', at, icon: '' });
  const ids = (before: AppNotification[], now: AppNotification[]) => freshNotifications(before, now).map((n) => n.id);

  it('finds new ones and sorts them by time', () => {
    expect(ids([item(1, 1)], [item(3, 9), item(1, 1), item(2, 5)])).toEqual([2, 3]);
  });
  it('says nothing when some were removed', () => {
    expect(ids([item(1, 1), item(2, 2)], [item(2, 2)])).toEqual([]);
  });
  it('leaves out what is older than the given moment', () => {
    expect(freshNotifications([], [item(1, 10), item(2, 20), item(3, 30)], 20).map((n) => n.id)).toEqual([3]);
  });
  it('leaves out our own ones', () => {
    expect(ids([], [item(1, 1, 'NobleDesktop'), item(2, 2)])).toEqual([2]);
  });
});
