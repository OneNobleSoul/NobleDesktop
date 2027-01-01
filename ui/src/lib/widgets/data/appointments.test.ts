import { describe, expect, it } from 'vitest';
import { isOn, onDay, partOf } from './appointments';

const span = (start: string, end: string, allDay = false) => ({ start, end, allDay });
const trip = span('2027-01-04T00:00', '2027-01-07T00:00', true);
const night = span('2027-01-04T22:00', '2027-01-05T02:00');
const long = span('2027-01-04T18:00', '2027-01-06T10:00');
const evening = span('2027-01-04T20:00', '2027-01-05T00:00');
const point = span('2027-01-05T00:00', '2027-01-05T00:00');

describe('isOn', () => {
  it('reaches over all its days and no further', () => {
    expect(['2027-01-03', '2027-01-04', '2027-01-06', '2027-01-07'].map((day) => isOn(trip, day))).toEqual([false, true, true, false]);
    expect(isOn(night, '2027-01-05')).toBe(true);
    expect(isOn(evening, '2027-01-05')).toBe(false);
  });
  it('counts one without a length on its day', () => {
    expect(isOn(point, '2027-01-05')).toBe(true);
    expect(isOn(point, '2027-01-04')).toBe(false);
  });
});

describe('partOf', () => {
  it('tells when it begins, ends or fills the day', () => {
    expect(partOf(trip, '2027-01-05')).toEqual({ whole: true, from: '', until: '' });
    expect(partOf(night, '2027-01-04')).toEqual({ whole: false, from: '22:00', until: '' });
    expect(partOf(night, '2027-01-05')).toEqual({ whole: false, from: '', until: '02:00' });
    expect(partOf(long, '2027-01-05')).toEqual({ whole: true, from: '', until: '' });
    expect(partOf(long, '2027-01-06')).toEqual({ whole: false, from: '', until: '10:00' });
  });
  it('ends a year', () => {
    expect(partOf(span('2026-12-30T10:00', '2027-01-01T00:00'), '2026-12-31').whole).toBe(true);
  });
});

it('sorts whole days first, then what goes on, then by time', () => {
  const noon = span('2027-01-05T12:00', '2027-01-05T13:00');
  const morning = span('2027-01-05T08:00', '2027-01-05T09:00');
  expect(onDay([noon, morning, night, evening, trip], '2027-01-05')).toEqual([trip, night, morning, noon]);
});
