import { describe, expect, it } from 'vitest';
import { parseTime, relativeTime } from './time';

const now = Date.UTC(2026, 5, 1, 12);

describe('time', () => {
  it('reads timestamps by their length', () => {
    expect(parseTime('1700000000', now)?.toISOString()).toBe('2023-11-14T22:13:20.000Z');
    expect(parseTime('1700000000123', now)?.getTime()).toBe(1700000000123);
    expect(parseTime('1700000000123456', now)?.getTime()).toBeCloseTo(1700000000123, 0);
    expect(parseTime('now', now)?.getTime()).toBe(now);
  });
  it('reads dates', () => {
    expect(parseTime('2026-05-01T12:00:00Z', now)?.getTime()).toBe(Date.UTC(2026, 4, 1, 12));
    expect(parseTime('2026-05-01 12:00+02:00', now)?.getTime()).toBe(Date.UTC(2026, 4, 1, 10));
    expect(parseTime('24.12.2026 18:30', now)).toEqual(new Date(2026, 11, 24, 18, 30));
    expect(parseTime('2026-12-24', now)).toEqual(new Date(2026, 11, 24));
  });
  it('refuses impossible dates and other numbers', () => {
    for (const text of ['31.02.2026', '2026-02-31', '2026-02-31T10:00Z', '24.12.2026 25:00', '12345', '1.2.3', 'later', '']) expect(parseTime(text, now)).toBeNull();
  });
  it('describes distances', () => {
    expect(relativeTime(now - 90_000, now, 'de')).toBe('vor 1 Minute');
    expect(relativeTime(now + 3 * 86_400_000, now, 'en')).toBe('in 3 days');
    expect(relativeTime(now, now, 'en')).toBe('now');
  });
});
