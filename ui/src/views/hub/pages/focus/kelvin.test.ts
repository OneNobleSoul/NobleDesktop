import { expect, it } from 'vitest';
import { kelvinToRgb } from './kelvin';

it('gets warmer with lower temperatures', () => {
  const [day, evening, candle] = [kelvinToRgb(6500), kelvinToRgb(3800), kelvinToRgb(1900)];
  expect(Math.min(...day)).toBeGreaterThan(0.96);
  expect(evening[0]).toBe(1);
  expect(evening[2]).toBeLessThan(day[2]);
  expect(candle[2]).toBeLessThan(0.05);
  expect(candle[1]).toBeLessThan(evening[1]);
});
