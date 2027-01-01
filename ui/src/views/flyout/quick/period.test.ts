import { expect, it } from 'vitest';
import { inPeriod } from './period';

const at = (h: number, m = 0) => new Date(2026, 0, 5, h, m);

it('knows the night, which crosses midnight', () => {
  const night = (h: number, m?: number) => inPeriod(at(h, m), '21:00', '07:00');
  expect([night(20, 59), night(21), night(0), night(6, 59), night(7), night(12)]).toEqual([false, true, true, true, false, false]);
});
it('knows a period within one day, and one that never begins', () => {
  expect([inPeriod(at(8), '09:30', '17:00'), inPeriod(at(9, 30), '09:30', '17:00'), inPeriod(at(17), '09:30', '17:00')]).toEqual([false, true, false]);
  expect(inPeriod(at(9), '09:00', '09:00')).toBe(false);
});
