import { describe, expect, it } from 'vitest';
import { dayName, daysBetween, isoDay, isoWeek, monthWeeks, parseDay, relativeTime, timeLeft } from './calendar';

describe('days', () => {
  it('reads and writes local dates', () => {
    expect(isoDay(parseDay('2026-02-28')!)).toBe('2026-02-28');
    expect(parseDay('2026-02-30')).toBeNull();
    expect(parseDay('soon')).toBeNull();
    expect(isoDay(parseDay('2026-12-24T18:00')!)).toBe('2026-12-24');
  });
  it('counts across daylight saving time and years', () => {
    expect(daysBetween(new Date(2026, 2, 28, 23), new Date(2026, 2, 30, 1))).toBe(2);
    expect(daysBetween(new Date(2026, 11, 31), new Date(2027, 0, 1))).toBe(1);
    expect(daysBetween(new Date(2026, 5, 2), new Date(2026, 5, 1))).toBe(-1);
  });
});

describe('isoWeek', () => {
  it('follows ISO 8601 at the turn of the year', () => {
    expect(isoWeek(new Date(2026, 11, 31))).toBe(53);
    expect(isoWeek(new Date(2027, 0, 3))).toBe(53);
    expect(isoWeek(new Date(2027, 0, 4))).toBe(1);
    expect(isoWeek(new Date(2024, 11, 30))).toBe(1);
  });
});

describe('monthWeeks', () => {
  it('starts on Monday or Sunday', () => {
    const monday = monthWeeks(2026, 11, false);
    expect(monday).toHaveLength(5);
    expect(monday[0]!.days[0]!.iso).toBe('2026-11-30');
    expect(monday[0]!.days[1]!).toMatchObject({ day: 1, inMonth: true });
    expect(monthWeeks(2026, 11, true)[0]!.days[0]!.iso).toBe('2026-11-29');
  });
  it('needs four to six rows', () => {
    expect(monthWeeks(2027, 1, false)).toHaveLength(4);
    expect(monthWeeks(2026, 7, false)).toHaveLength(6);
  });
  it('accepts months outside of the year', () => {
    expect(monthWeeks(2026, 12, false)[1]!.days[0]!.iso).toBe('2027-01-04');
  });
});

describe('timeLeft', () => {
  it('splits into days, hours and minutes', () => {
    expect(timeLeft(new Date(2026, 11, 24), new Date(2026, 11, 22, 18, 30))).toEqual({ past: false, days: 1, hours: 5, minutes: 30 });
  });
  it('counts up afterwards', () => {
    expect(timeLeft(new Date(2026, 11, 24), new Date(2026, 11, 26, 1, 0))).toEqual({ past: true, days: 2, hours: 1, minutes: 0 });
  });
});

describe('names', () => {
  const today = new Date(2026, 11, 30);
  it('uses short names for near days', () => {
    expect(dayName(new Date(2026, 11, 30), today, 'de-DE')).toBe('heute');
    expect(dayName(new Date(2026, 11, 31), today, 'en-GB')).toBe('tomorrow');
    expect(dayName(new Date(2027, 0, 2), today, 'de-DE')).toBe('Samstag');
    expect(dayName(new Date(2027, 0, 12), today, 'de-DE')).toBe('12. Jan.');
    expect(dayName(new Date(2025, 0, 12), today, 'en-GB')).toBe('12 Jan 2025');
  });
  it('rounds distances', () => {
    expect(relativeTime(20 * 60_000, 'en-GB')).toBe('in 20 min');
    expect(relativeTime(-3 * 3600_000, 'en-GB')).toBe('3 hr ago');
    expect(relativeTime(26 * 3600_000, 'de-DE')).toBe('morgen');
  });
});
