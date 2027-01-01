import { afterEach, describe, expect, it } from 'vitest';
import { mondayOf, moveDay, weekDays } from './week';

const zone = process.env.TZ;
afterEach(() => {
  if (zone === undefined) delete process.env.TZ;
  else process.env.TZ = zone;
});

// The clock changes at 2 am in Berlin and changed at midnight in Sao Paulo, so that day began at 1 am.
describe.each(['Europe/Berlin', 'America/Sao_Paulo', 'America/New_York', 'Pacific/Auckland', 'UTC'])('days in %s', (tz) => {
  it('starts a week on Monday', () => {
    process.env.TZ = tz;
    expect(new Intl.DateTimeFormat().resolvedOptions().timeZone).toBe(tz);
    expect(mondayOf('2026-06-15')).toBe('2026-06-15');
    expect(mondayOf('2026-06-21')).toBe('2026-06-15');
    expect(mondayOf('2026-06-22')).toBe('2026-06-22');
  });

  it('crosses the end of months and years', () => {
    process.env.TZ = tz;
    expect(weekDays(mondayOf('2027-01-01'))).toEqual(['2026-12-28', '2026-12-29', '2026-12-30', '2026-12-31', '2027-01-01', '2027-01-02', '2027-01-03']);
    expect(weekDays('2028-02-28').slice(0, 3)).toEqual(['2028-02-28', '2028-02-29', '2028-03-01']);
    expect(moveDay('2027-01-01', -1)).toBe('2026-12-31');
  });

  it('neither skips nor repeats a day when the clocks change', () => {
    process.env.TZ = tz;
    for (const start of ['2018-10-29', '2018-02-12', '2026-03-23', '2026-10-19', '2026-03-02', '2026-10-26', '2026-04-05']) {
      let day = start;
      for (let i = 1; i <= 21; i++) {
        const next = moveDay(day, 1);
        expect(next > day, `${day} ${next}`).toBe(true);
        expect(moveDay(start, i)).toBe(next);
        expect(moveDay(next, -1)).toBe(day);
        day = next;
      }
      expect((Date.parse(day) - Date.parse(start)) / 864e5).toBe(21);
    }
  });
});

it('leaves something that is no day alone', () => {
  expect(moveDay('', 1)).toBe('');
  expect(mondayOf('2026-02-30')).toBe('2026-02-30');
});
