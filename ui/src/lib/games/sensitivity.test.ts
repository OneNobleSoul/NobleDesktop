import { describe, expect, it } from 'vitest';
import { cmPerTurn, decimals, DPI, edpi, GAMES, isOff, lifts, places, readNumber, rules, SENS, sensFor, sensGame, type SensGame } from './sensitivity';

describe('distance for a full turn', () => {
  it('matches known values', () => {
    expect(cmPerTurn('valorant', 0.4, 800)).toBeCloseTo(40.82, 2);
    expect(cmPerTurn('cs2', 2, 800)).toBeCloseTo(25.98, 2);
    expect(cmPerTurn('overwatch', 5, 800)).toBeCloseTo(34.64, 2);
    expect(cmPerTurn('fortnite', 10, 800)).toBeCloseTo(20.58, 2);
    expect(edpi(0.4, 800)).toBe(320);
  });
  it('counts how often the mouse is put back', () => {
    expect([10, 45, 45.1, 90, 200].map((cm) => lifts(cm))).toEqual([0, 0, 1, 1, 4]);
  });
  it('leaves something of tiny numbers', () => {
    expect([2_612_571, 40.816, 0.5, 0.04, 0.0002, 0].map((n) => n.toFixed(places(n)))).toEqual(['2612571', '40.8', '0.5', '0.04', '0.0002', '0.0']);
  });
});

describe('the same feeling in another game', () => {
  const from = (game: SensGame, sens = 0.4, dpi = 800) => sensFor(game, cmPerTurn('valorant', sens, dpi), dpi);

  it('rounds like the games do', () => {
    expect(GAMES.map((game) => from(game).value)).toEqual([0.4, 1.273, 1.27, 4.24, 4.24, 5, 5]);
    expect(GAMES.filter((game) => isOff(from(game)))).toEqual(['siege']);
    expect(from('siege').off).toBeCloseTo(0.0231, 3);
  });
  it('never leaves what the game takes', () => {
    expect(from('siege', 0.01)).toMatchObject({ value: 1 });
    expect(from('siege', 0.01).off).toBeGreaterThan(1);
    expect(from('siege', 50).value).toBe(100);
    expect(from('siege', 50).off).toBeLessThan(-0.5);
    for (const game of GAMES) {
      for (const sens of [SENS.min, 0.03, 1, SENS.max]) {
        const { value } = from(game, sens, DPI.min);
        expect(value).toBeGreaterThanOrEqual(SENS.min);
        expect(value).toBeLessThanOrEqual(SENS.max);
        expect(decimals(value)).toBeLessThanOrEqual(rules[game].digits);
      }
    }
  });
  it('keeps the feeling when the DPI change', () => {
    expect(sensFor('valorant', cmPerTurn('valorant', 0.4, 800), 1600)).toEqual({ value: 0.2, off: expect.closeTo(0) });
  });
  it('finds the sensitivity for a distance', () => {
    expect(sensFor('valorant', 30, 800).value).toBe(0.544);
  });
  it('falls back to a game it knows', () => {
    expect([sensGame('siege'), sensGame('tetris'), sensGame('')]).toEqual(['siege', 'valorant', 'valorant']);
  });
});

describe('typed numbers', () => {
  const dpi = (text: string) => readNumber(text, { ...DPI, whole: true });
  const sens = (text: string) => readNumber(text, SENS);

  it('takes a comma and a point', () => {
    expect(['0.4', '0,4', ' 0,40 ', ',4', '2', '1.', '1.600'].map(sens)).toEqual([0.4, 0.4, 0.4, 0.4, 2, 1, 1.6]);
  });
  it('takes grouped digits in whole numbers', () => {
    expect(['800', '1.600', '1,600', '12 800', '64000'].map(dpi)).toEqual([800, 1600, 1600, 12_800, 64_000]);
  });
  it('says what is wrong', () => {
    expect(['', '  ', 'abc', '-1', '1e3', '1.2.3', '0', '1001', 'Infinity', '0x10'].map(sens)).toEqual(['empty', 'empty', 'number', 'number', 'number', 'number', 'range', 'range', 'number', 'number']);
    expect(['800.5', '49', '64001', '1.60'].map(dpi)).toEqual(['number', 'range', 'range', 'number']);
  });
});
