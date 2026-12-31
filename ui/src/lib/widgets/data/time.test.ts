import { describe, expect, it } from 'vitest';
import { countdownText, spokenTime, timeParts, trackTime, uptimeText } from './time';

const say = (h: number, m: number, locale: 'de' | 'en') => {
  const t = spokenTime(h, m, locale);
  return `${t.lead} ${t.hour}`;
};

describe('timeParts', () => {
  it('formats 24 and 12 hours', () => {
    expect(timeParts(0, 5, 9, false)).toEqual({ hours: '00', minutes: '05', seconds: '09', suffix: '' });
    expect(timeParts(0, 5, 9, true)).toMatchObject({ hours: '12', suffix: 'AM' });
    expect(timeParts(12, 0, 0, true)).toMatchObject({ hours: '12', suffix: 'PM' });
    expect(timeParts(23, 0, 0, true)).toMatchObject({ hours: '11', suffix: 'PM' });
  });
});

describe('spokenTime', () => {
  it('speaks German', () => {
    expect(say(13, 0, 'de')).toBe('es ist eins');
    expect(say(15, 10, 'de')).toBe('zehn nach drei');
    expect(say(15, 25, 'de')).toBe('fünf vor halb vier');
    expect(say(15, 30, 'de')).toBe('halb vier');
    expect(say(23, 45, 'de')).toBe('Viertel vor zwölf');
    expect(say(12, 30, 'de')).toBe('halb eins');
  });
  it('speaks English', () => {
    expect(say(3, 1, 'en')).toBe('it’s three');
    expect(say(3, 30, 'en')).toBe('half past three');
    expect(say(3, 44, 'en')).toBe('quarter to four');
  });
  it('rounds the last minutes to the next hour', () => {
    expect(say(14, 58, 'de')).toBe('es ist drei');
    expect(say(23, 59, 'en')).toBe('it’s twelve');
  });
});

describe('durations', () => {
  it('counts down without showing zero early', () => {
    expect(countdownText(60_000)).toBe('1:00');
    expect(countdownText(59_001)).toBe('1:00');
    expect(countdownText(1)).toBe('0:01');
    expect(countdownText(-5)).toBe('0:00');
    expect(countdownText(5_400_000)).toBe('1:30:00');
  });
  it('formats tracks and uptime', () => {
    expect(trackTime(74_900)).toBe('1:14');
    expect(uptimeText(59)).toBe('0 min');
    expect(uptimeText(18_400)).toBe('5 h 6 min');
    expect(uptimeText(200_000)).toBe('2 d 7 h');
  });
});
