import { describe, expect, it } from 'vitest';
import type { Wear } from '../types';
import { seasonalHead, worn } from './season';

const on = (month: number, day: number, hour = 12) => seasonalHead(new Date(2026, month - 1, day, hour));
const bare: Wear = { head: 'none', face: 'glasses', neck: 'bow' };

describe('seasonalHead', () => {
  it('celebrates the turn of the year', () => {
    expect([on(12, 30), on(12, 31, 0), on(12, 31, 23), on(1, 1, 0), on(1, 1, 23), on(1, 2)]).toEqual(['none', 'party', 'party', 'party', 'party', 'none']);
  });
  it('is Santa from the first of December to Boxing Day', () => {
    expect([on(11, 30), on(12, 1), on(12, 26), on(12, 27)]).toEqual(['none', 'santa', 'santa', 'none']);
  });
  it('is a witch in the last week of October', () => {
    expect([on(10, 24), on(10, 25), on(10, 31), on(11, 1)]).toEqual(['none', 'witch', 'witch', 'none']);
  });
  it('wears nothing for the rest of the year', () => {
    for (let month = 2; month <= 9; month++) for (const day of [1, 25, 26, 28]) expect(on(month, day)).toBe('none');
  });
});

describe('worn', () => {
  const eve = new Date(2026, 11, 24);
  it('fills an empty head and keeps the rest', () => expect(worn(bare, true, eve)).toEqual({ head: 'santa', face: 'glasses', neck: 'bow' }));
  it('keeps a hat of your own', () => expect(worn({ ...bare, head: 'crown' }, true, eve).head).toBe('crown'));
  it('does nothing when it is switched off', () => expect(worn(bare, false, eve)).toBe(bare));
  it('wears a headset during a game, but not over a hat', () => {
    expect(worn(bare, true, eve, true).head).toBe('headset');
    expect(worn(bare, false, eve, true).head).toBe('headset');
    expect(worn({ ...bare, head: 'crown' }, true, eve, true).head).toBe('crown');
  });
  it('hands back the same object on ordinary days', () => expect(worn(bare, true, new Date(2026, 5, 1))).toBe(bare));
});
