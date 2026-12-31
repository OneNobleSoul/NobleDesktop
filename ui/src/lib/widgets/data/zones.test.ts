import { describe, expect, it } from 'vitest';
import { isZone, matchZone, offsetText, zoneCity, zoneTime } from './zones';

describe('zoneTime', () => {
  const now = new Date('2026-12-31T20:30:00Z');
  it('reads the wall clock of a zone', () => {
    expect(zoneTime('Asia/Tokyo', now)).toMatchObject({ hours: 5, minutes: 30 });
    expect(zoneTime('Asia/Kolkata', now)).toMatchObject({ hours: 2, minutes: 0 });
    expect(zoneTime('Mars/Base', now)).toBeNull();
    expect(zoneTime('', now)).toBeNull();
  });
  it('knows the difference between two zones', () => {
    const tokyo = zoneTime('Asia/Tokyo', now)!;
    const york = zoneTime('America/New_York', now)!;
    expect(tokyo.offset - york.offset).toBe(14 * 60);
    expect(tokyo.dayShift - york.dayShift).toBe(1);
  });
});

it('formats names and offsets', () => {
  expect(zoneCity('America/Argentina/Buenos_Aires')).toBe('Buenos Aires');
  expect(offsetText(330)).toBe('+5:30');
  expect(offsetText(-180)).toBe('−3');
  expect(offsetText(0)).toBe('');
  expect(isZone('Europe/Berlin')).toBe(true);
  expect(isZone('')).toBe(false);
});

it('matches typed places', () => {
  expect(matchZone('berlin')).toBe('Europe/Berlin');
  expect(matchZone('new york')).toBe('America/New_York');
  expect(matchZone('America/New_York')).toBe('America/New_York');
  expect(matchZone('Tok')).toBe('Asia/Tokyo');
  expect(matchZone('Atlantis')).toBeNull();
  expect(matchZone(' ')).toBeNull();
});
