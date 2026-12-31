import { describe, expect, it } from 'vitest';
import { addDays } from './calendar';
import { lineOfDay, linesOf } from './quote';
import { quotes } from './quotes';

const start = new Date(2026, 9, 24, 23, 59);

describe('built-in lines', () => {
  it.each(['de', 'en'] as const)('%s: at least sixty different short ones', (locale) => {
    const list = quotes[locale];
    expect(new Set(list).size).toBe(list.length);
    expect(list.length).toBeGreaterThanOrEqual(60);
    for (const line of list) {
      expect(line.length, line).toBeLessThanOrEqual(80);
      expect(line, line).toMatch(/^[^!–—"„]+[.?]$/);
    }
  });
});

describe('lineOfDay', () => {
  it('stays for the day and changes at midnight, also when the clocks change', () => {
    const lines = quotes.de;
    for (let i = 0; i < 400; i++) {
      const day = addDays(start, i);
      expect(lineOfDay(lines, new Date(day.getFullYear(), day.getMonth(), day.getDate()))).toBe(lineOfDay(lines, day));
      expect(lineOfDay(lines, addDays(day, 1))).not.toBe(lineOfDay(lines, day));
    }
  });
  it.each([1, 2, 5, 6, 12, 66])('shows all of %i lines before one comes back', (n) => {
    const lines = Array.from({ length: n }, (_, i) => `line ${i}`);
    expect(new Set(lines.map((_, i) => lineOfDay(lines, start, i))).size).toBe(n);
  });
  it('works for days before the start of counting and without lines', () => {
    expect(['a', 'b', 'c']).toContain(lineOfDay(['a', 'b', 'c'], new Date(1999, 5, 1)));
    expect(lineOfDay([], start)).toBe('');
  });
});

it('prefers the lines of the user', () => {
  expect(linesOf('  one \r\n\n two\n   ', 'en')).toEqual(['one', 'two']);
  expect(linesOf(' \n ', 'en')).toBe(quotes.en);
  expect(linesOf('x'.repeat(4000), 'de')[0]).toHaveLength(280);
});
