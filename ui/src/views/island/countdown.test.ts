import { describe, expect, it } from 'vitest';
import type { Appointment } from '$lib/types';
import { minutesTo, upcoming } from './countdown';

const MINUTE = 60_000;
const START = 1_800_000_000_000;
const one = (id: string, part: Partial<Appointment> = {}): Appointment => ({
  id, calendar: 'work', color: '', title: id, place: '', allDay: false, start: '', end: '', startAt: START, endAt: START + 30 * MINUTE, joinName: '', joinHost: '', ...part,
});
const shown = (list: Appointment[], minutes: number, part: Partial<Parameters<typeof upcoming>[2]> = {}) =>
  upcoming(list, START + minutes * MINUTE, { silent: new Set(), lead: 10, told: new Set(['a', 'b']), ...part })?.id;

describe('upcoming', () => {
  it('lasts from the note until one minute after the start', () => {
    expect([-10.01, -1, 0, 0.9, 1].map((minutes) => shown([one('a')], minutes))).toEqual(['a', 'a', 'a', 'a', undefined]);
  });
  it('waits for the note, but not for long', () => {
    expect(shown([one('new')], -9.5)).toBeUndefined();
    expect(shown([one('new')], -9)).toBe('new');
  });
  it('leaves out whole days, silent calendars and everything when nothing reminds', () => {
    expect(shown([one('a', { allDay: true })], -5)).toBeUndefined();
    expect(shown([one('a')], -5, { silent: new Set(['work']) })).toBeUndefined();
    expect(shown([one('a')], -5, { lead: 0 })).toBeUndefined();
  });
  it('shows the next one first, and of two at the same time the one to join', () => {
    expect(shown([one('b', { startAt: START + 5 * MINUTE }), one('a')], -2)).toBe('a');
    expect(shown([one('a'), one('b', { joinName: 'Zoom' })], -2)).toBe('b');
  });
});

it('counts whole minutes down to the start', () => {
  expect([-10 * MINUTE, 5 - 10 * MINUTE, -1, 0, 20_000].map((ms) => minutesTo(one('a'), START + ms))).toEqual([10, 10, 1, 0, 0]);
});
