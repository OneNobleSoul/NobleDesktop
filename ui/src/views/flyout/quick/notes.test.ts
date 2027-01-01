import { describe, expect, it } from 'vitest';
import type { AppNotification } from '$lib/types';
import { age, groupNotes } from './notes';

const note = (id: number, app: string, at: number, icon = ''): AppNotification => ({ id, app, title: `${id}`, text: '', at, icon });
const ids = (notes: AppNotification[]) => groupNotes(notes).map((g) => [g.app, g.items.map((n) => n.id)]);

describe('groupNotes', () => {
  it('sorts programs by their latest news', () => {
    expect(ids([note(1, 'Mail', 10), note(2, 'Chat', 30), note(3, 'Mail', 40), note(4, 'Chat', 20)])).toEqual([['Mail', [3, 1]], ['Chat', [2, 4]]]);
  });
  it('puts the later one first when both came at the same moment', () => {
    expect(ids([note(7, 'Mail', 5), note(8, 'Mail', 5)])).toEqual([['Mail', [8, 7]]]);
  });
  it('takes the icon from any entry that has one', () => {
    expect(groupNotes([note(2, 'Mail', 2), note(1, 'Mail', 1, 'data:a')])[0]?.icon).toBe('data:a');
  });
  it('leaves the list it was given alone', () => {
    const list = [note(1, 'A', 1), note(2, 'A', 2)];
    groupNotes(list);
    expect(list.map((n) => n.id)).toEqual([1, 2]);
    expect(groupNotes([])).toEqual([]);
  });
});

describe('age', () => {
  const now = new Date(2026, 2, 30, 0, 30).getTime();
  const ago = (minutes: number) => age(now - minutes * 60_000, now);
  it('counts minutes up to an hour, also across midnight', () => {
    expect(ago(0)).toEqual({ kind: 'now' });
    expect(ago(1)).toEqual({ kind: 'minutes', n: 1 });
    expect(ago(59)).toEqual({ kind: 'minutes', n: 59 });
  });
  it('knows the day', () => {
    expect(ago(61)).toEqual({ kind: 'yesterday' });
    expect(age(new Date(2026, 2, 28, 23, 59).getTime(), now)).toEqual({ kind: 'earlier' });
    expect(age(new Date(2026, 2, 30, 8).getTime(), new Date(2026, 2, 30, 20).getTime())).toEqual({ kind: 'today' });
  });
  it('does not count backwards when the clock was set back', () => {
    expect(age(now + 3_600_000, now)).toEqual({ kind: 'now' });
  });
});
