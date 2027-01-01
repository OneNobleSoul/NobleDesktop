import { describe, expect, it } from 'vitest';
import type { AutoLookRule, Look } from '$lib/types';
import { daySpans, minutes, nextLook, nextTimes, ruleAt, weekday } from './rules';

const rule = (id: string, from: string, to: string, days: number[] = []): AutoLookRule => ({ id, lookId: id, from, to, days });
// 2026-06-01 is a Monday.
const at = (day: number, hour: number, minute = 0) => new Date(2026, 5, day, hour, minute);

describe('minutes', () => {
  it('reads clock times', () => {
    expect(minutes('07:30')).toBe(450);
    expect(minutes('24:00')).toBe(0);
    expect(minutes('nonsense')).toBe(0);
  });
});

describe('daySpans', () => {
  it('splits a rule over midnight', () => {
    expect(daySpans({ from: '06:00', to: '18:00' })).toEqual([{ start: 0.25, end: 0.75 }]);
    expect(daySpans({ from: '18:00', to: '06:00' })).toEqual([{ start: 0.75, end: 1 }, { start: 0, end: 0.25 }]);
    expect(daySpans({ from: '18:00', to: '00:00' })).toEqual([{ start: 0.75, end: 1 }]);
    expect(daySpans({ from: '08:00', to: '08:00' })).toEqual([{ start: 0, end: 1 }]);
  });
});

describe('ruleAt', () => {
  it('knows the weekday', () => {
    expect(weekday(at(1, 12))).toBe(1);
    expect(weekday(at(7, 12))).toBe(7);
  });
  it('prefers the upper rule', () => {
    const rules = [rule('a', '08:00', '12:00'), rule('b', '10:00', '20:00')];
    expect(ruleAt(rules, at(1, 11))?.id).toBe('a');
    expect(ruleAt(rules, at(1, 12))?.id).toBe('b');
    expect(ruleAt(rules, at(1, 21))).toBeUndefined();
  });
  it('skips rules without a look and treats equal times as the whole day', () => {
    expect(ruleAt([{ ...rule('a', '08:00', '12:00'), lookId: '' }, rule('b', '08:00', '08:00')], at(1, 9))?.id).toBe('b');
    expect(ruleAt([rule('b', '08:00', '08:00', [1])], at(2, 7))?.id).toBe('b');
  });
  it('counts the hours after midnight to the evening before', () => {
    const friday = [rule('night', '20:00', '06:00', [5])];
    expect(ruleAt(friday, at(5, 23))?.id).toBe('night');
    expect(ruleAt(friday, at(6, 3))?.id).toBe('night');
    expect(ruleAt(friday, at(5, 3))).toBeUndefined();
    expect(ruleAt(friday, at(6, 23))).toBeUndefined();
  });
});

describe('nextLook', () => {
  const look = (id: string, scheme: string) => ({ id, appearance: { palette: { scheme } } }) as unknown as Look;
  const looks = [look('a', 'dark'), look('b', 'dark'), look('c', 'light')];
  it('takes the selected one, then one with the other brightness', () => {
    expect(nextLook([], looks, 'b')).toBe('b');
    expect(nextLook([], looks, '')).toBe('a');
    expect(nextLook([rule('b', '07:00', '19:00')], looks, 'b')).toBe('c');
    expect(nextLook([rule('c', '07:00', '19:00')], looks, '')).toBe('a');
    expect(nextLook([], [], '')).toBe('');
  });
});

describe('nextTimes', () => {
  it('continues where the last rule ends', () => {
    expect(nextTimes([])).toEqual({ from: '07:00', to: '19:00' });
    expect(nextTimes([rule('a', '07:00', '19:00')])).toEqual({ from: '19:00', to: '07:00' });
  });
});
