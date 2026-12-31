import { describe, expect, it } from 'vitest';
import { localIso, parseQuickReminder } from './quickReminder';

/** Wednesday, 10:12:20. */
const now = new Date(2026, 11, 30, 10, 12, 20);
const read = (input: string, at = now): string => {
  const r = parseQuickReminder(input, at);
  return r.ok ? `${localIso(r.value.at)} ${r.value.repeat} ${r.value.text}` : `missing ${r.missing}`;
};

describe('parseQuickReminder', () => {
  it.each([
    ['15:30 Zahnarzt', '2026-12-30T15:30 none Zahnarzt'],
    ['Zahnarzt um 15:30 Uhr', '2026-12-30T15:30 none Zahnarzt'],
    ['9 Uhr Zeitung', '2026-12-31T09:00 none Zeitung'],
    ['um 9 Zeitung', '2026-12-30T21:00 none Zeitung'],
    ['um halb 4 Mia abholen', '2026-12-30T15:30 none Mia abholen'],
    ['18.45 Uhr Zug', '2026-12-30T18:45 none Zug'],
    ['in 20 min Tee', '2026-12-30T10:32 none Tee'],
    ['in 2 Stunden Wäsche', '2026-12-30T12:12 none Wäsche'],
    ['in einer halben Stunde anrufen', '2026-12-30T10:42 none anrufen'],
    ['in 1 h 30 min Pizza', '2026-12-30T11:42 none Pizza'],
    ['in 1,5 Stunden Pizza', '2026-12-30T11:42 none Pizza'],
    ['morgen 9 Uhr Müll rausbringen', '2026-12-31T09:00 none Müll rausbringen'],
    ['morgen Müll rausbringen', '2026-12-31T09:00 none Müll rausbringen'],
    ['morgen früh Blumen gießen', '2026-12-31T08:00 none Blumen gießen'],
    ['übermorgen 14:00 Paket', '2027-01-01T14:00 none Paket'],
    ['heute Abend Film', '2026-12-30T19:00 none Film'],
    ['Montag 10 Uhr Meeting', '2027-01-04T10:00 none Meeting'],
    ['Mittwoch 9 Uhr Markt', '2027-01-06T09:00 none Markt'],
    ['am Freitag Miete', '2027-01-01T09:00 none Miete'],
    ['Montag Morgen Sport', '2027-01-04T08:00 none Sport'],
    ['Fr. 17:00 Feierabend', '2027-01-01T17:00 none Feierabend'],
    ['24.12. 18:00 Bescherung', '2027-12-24T18:00 none Bescherung'],
    ['5. Januar 9 Uhr TÜV', '2027-01-05T09:00 none TÜV'],
    ['in 3 Tagen Geschenk', '2027-01-02T09:00 none Geschenk'],
    ['jeden Tag 8:00 Vitamine', '2026-12-31T08:00 daily Vitamine'],
    ['werktags 9 Uhr Standup', '2026-12-31T09:00 weekdays Standup'],
    ['jeden Montag 9:00 Bericht', '2027-01-04T09:00 weekly Bericht'],
    ['Erinnere mich an Zahnarzt 15:30', '2026-12-30T15:30 none Zahnarzt'],
  ])('German: %s', (input, expected) => expect(read(input)).toBe(expected));

  it.each([
    ['in 20 min tea', '2026-12-30T10:32 none tea'],
    ['in an hour call mum', '2026-12-30T11:12 none call mum'],
    ['in half an hour stretch', '2026-12-30T10:42 none stretch'],
    ['3pm dentist', '2026-12-30T15:00 none dentist'],
    ['3:15 p.m. dentist', '2026-12-30T15:15 none dentist'],
    ['dentist at 3', '2026-12-30T15:00 none dentist'],
    ['tomorrow at 3 dentist', '2026-12-31T15:00 none dentist'],
    ['tomorrow 9am bins', '2026-12-31T09:00 none bins'],
    ['next Wednesday 9am market', '2027-01-06T09:00 none market'],
    ['January 5 9am car check', '2027-01-05T09:00 none car check'],
    ['2027-02-01 12:00 taxes', '2027-02-01T12:00 none taxes'],
    ['every day 8am vitamins', '2026-12-31T08:00 daily vitamins'],
    ['every friday 5pm beer', '2027-01-01T17:00 weekly beer'],
    ['remind me to stretch at 11:00', '2026-12-30T11:00 none stretch'],
    ['tonight film', '2026-12-30T20:00 none film'],
  ])('English: %s', (input, expected) => expect(read(input)).toBe(expected));

  it('keeps ordinary words', () => {
    expect(read('15:30 do laundry')).toBe('2026-12-30T15:30 none do laundry');
    expect(read('15:30 Raum 12 aufräumen')).toBe('2026-12-30T15:30 none Raum 12 aufräumen');
    expect(read('15:30 Version 2.4 testen')).toBe('2026-12-30T15:30 none Version 2.4 testen');
    expect(read('18:00 buy sun cream')).toBe('2026-12-30T18:00 none buy sun cream');
    expect(read('15:30 Montage prüfen')).toBe('2026-12-30T15:30 none Montage prüfen');
  });

  it('says what is missing', () => {
    expect(read('Zahnarzt')).toBe('missing time');
    expect(read('')).toBe('missing time');
    expect(read('heute Zahnarzt')).toBe('missing time');
    expect(read('25:99 Zahnarzt')).toBe('missing time');
    expect(read('31.02. 9:00 Zahnarzt')).toBe('missing time');
    expect(read('heute 9:00 Zahnarzt')).toBe('missing time');
    expect(read('15:30')).toBe('missing text');
  });

  it('moves weekday reminders over the weekend', () => {
    expect(read('werktags 9 Uhr Standup', new Date(2027, 0, 1, 12))).toBe('2027-01-04T09:00 weekdays Standup');
  });

  it('stays fast with odd input', () => {
    const start = performance.now();
    parseQuickReminder('in 1 in 1 1.1.1.1. um um '.repeat(400), now);
    parseQuickReminder(' '.repeat(5000), now);
    expect(performance.now() - start).toBeLessThan(200);
  });
});
