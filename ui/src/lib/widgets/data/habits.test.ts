import { describe, expect, it } from 'vitest';
import type { Habit } from '../../types';
import { isoDay } from './calendar';
import { clicked, isDone, lastWeeks, longestStreak, sortHabits, streak, toneOf, weekOf } from './habits';

const habit = (part: Partial<Habit>): Habit => ({ id: 'h', title: 'h', icon: '', color: '', goal: 1, log: {}, order: 1, createdAt: 0, ...part });
const days = (dates: Date[]) => dates.map(isoDay);

describe('weeks', () => {
  it('start on Monday or on Sunday and contain today', () => {
    const sunday = new Date(2027, 0, 3, 23, 59);
    expect(days(weekOf(sunday, false))).toEqual(['2026-12-28', '2026-12-29', '2026-12-30', '2026-12-31', '2027-01-01', '2027-01-02', '2027-01-03']);
    expect(days(weekOf(sunday, true))[0]).toBe('2027-01-03');
  });
  it('follow each other without a gap, also when the clocks change', () => {
    const all = lastWeeks(new Date(2026, 10, 4, 0, 30), 40, false).flat();
    expect(new Set(days(all)).size).toBe(280);
    expect(days(all)).toEqual([...days(all)].sort());
    expect(all.at(-1)!.getDay()).toBe(0);
  });
});

describe('streak', () => {
  it('counts across months and years, and today does not break it', () => {
    const log = { '2026-12-30': 1, '2026-12-31': 1, '2027-01-01': 1 };
    expect(streak(habit({ log }), '2027-01-01')).toBe(3);
    expect(streak(habit({ log }), '2027-01-02')).toBe(3);
    expect(streak(habit({ log }), '2027-01-03')).toBe(0);
  });
  it('needs the whole goal of a day', () => {
    const log = { '2026-05-01': 8, '2026-05-02': 7, '2026-05-03': 9 };
    expect(streak(habit({ log, goal: 8 }), '2026-05-03')).toBe(1);
    expect(streak(habit({ log, goal: 7 }), '2026-05-03')).toBe(3);
  });
  it('remembers the longest one and ignores zeros', () => {
    const log = { '2026-02-27': 1, '2026-02-28': 1, '2026-03-01': 1, '2026-03-02': 0, '2026-03-03': 1 };
    expect(longestStreak(habit({ log }))).toBe(3);
    expect(longestStreak(habit({}))).toBe(0);
  });
  it('survives a broken date', () => expect(streak(habit({}), 'nope')).toBe(0));
});

it('counts up to the goal and starts again', () => {
  expect([0, 1, 2, 3, 7].map((n) => clicked(n, 3))).toEqual([1, 2, 3, 0, 0]);
  expect(clicked(0, 0)).toBe(1);
  expect(isDone(habit({ goal: 0 }), '2026-01-01')).toBe(false);
});

it('keeps the order of the user', () => {
  expect(sortHabits([habit({ id: 'c', order: 2 }), habit({ id: 'b', order: 1, createdAt: 9 }), habit({ id: 'a', order: 1, createdAt: 2 })]).map((h) => h.id)).toEqual(['a', 'b', 'c']);
});

it('puts readable text on every colour', () => {
  expect(toneOf('#ffe08a')).toContain('--on-tone:#0b0d12');
  expect(toneOf('#1d2a6b')).toContain('--on-tone:#ffffff');
  expect(toneOf('')).toContain('var(--on-accent)');
});
