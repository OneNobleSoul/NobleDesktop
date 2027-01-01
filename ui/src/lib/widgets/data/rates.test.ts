import { beforeAll, expect, it } from 'vitest';
import { setLanguage } from '../../state/i18n.svelte';
import { rate, scaleMax, sparkPoints } from './rates';

beforeAll(() => setLanguage('de'));

it('chooses a fitting unit', () => {
  expect(rate(0, 'bytes')).toEqual({ value: '0', unit: 'KB/s' });
  expect(rate(512 * 1024, 'bytes')).toEqual({ value: '512', unit: 'KB/s' });
  expect(rate(1024 * 1024 - 1, 'bytes')).toEqual({ value: '1,0', unit: 'MB/s' });
  expect(rate(12_500_000, 'bits')).toEqual({ value: '100', unit: 'Mbit/s' });
  expect(rate(-5, 'bits').value).toBe('0');
});

it('puts new values on the right', () => {
  expect(sparkPoints([0, 1], 1, 4)).toBe('2,100.0 3,4.0');
  expect(sparkPoints([1], 1, 1, true)).toBe('0,96.0');
  expect(sparkPoints([5], 0, 1)).toBe('0,4.0');
});

it('scales in steps', () => {
  expect(scaleMax([], 100)).toBe(100);
  expect(scaleMax([50, 210], 100)).toBe(400);
});
