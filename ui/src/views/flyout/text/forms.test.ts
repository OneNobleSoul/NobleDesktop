import { expect, it } from 'vitest';
import { columnWidth, formsOf, oneLine } from './forms';

it('offers only the forms that differ', () => {
  expect(formsOf({ lines: 'WLAN', table: '' })).toEqual({ lines: 'WLAN' });
  expect(formsOf({ lines: 'a\n\nb', table: '' })).toEqual({ lines: 'a\n\nb', single: 'a b' });
  expect(Object.keys(formsOf({ lines: 'Tee 4\nMilch 1', table: 'Tee\t4\nMilch\t1' }))).toEqual(['lines', 'table', 'single']);
});

it('joins words that were divided at the end of a line', () => {
  expect(oneLine('Der Nordbahn-\nhof ist\r\n geschlossen. ')).toBe('Der Nordbahnhof ist geschlossen.');
  expect(oneLine('Ein-\nund Ausgang')).toBe('Ein- und Ausgang');
  expect(oneLine('Baden-\nWürttemberg, 10-\n12 Uhr')).toBe('Baden- Württemberg, 10- 12 Uhr');
  expect(oneLine('Spiel-\nobjekt')).toBe('Spielobjekt');
});

it('leaves room for the longest cell of a table', () => {
  expect(columnWidth('Nordbahnhof\t14:05\nHafen\t14:20 und ein langer Rest')).toBe(13);
  expect(columnWidth('')).toBe(6);
  expect(columnWidth(`${'x'.repeat(500)}\t1`)).toBe(32);
});
