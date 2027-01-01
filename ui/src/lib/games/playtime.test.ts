import { describe, expect, it } from 'vitest';
import type { PlayedDay } from '../types';
import { axisLines, duration, lastDays, programName, ranking, shares, thisWeek, total } from './playtime';

const game = (id: string, minutes: number) => ({ id, name: id.toUpperCase(), seconds: minutes * 60 });
const day = (date: string, ...games: ReturnType<typeof game>[]): PlayedDay => ({ date, games });
const plain = (text: string) => text.replaceAll('\u00a0', ' ');

it('writes durations', () => {
  const written = [0, 20, 60, 45 * 60 + 59, 3600, 2 * 3600 + 5 * 60, 39 * 3600 + 16 * 60].map((s) => plain(duration(s)));
  expect(written).toEqual(['0 min', '1 min', '1 min', '45 min', '1 h', '2 h 05 min', '39 h 16 min']);
  expect(duration(2 * 3600 + 5 * 60)).not.toContain(' ');
});

describe('days', () => {
  const days = [day('2026-10-18', game('a', 10)), day('2026-10-19', game('a', 20)), day('2026-10-25', game('a', 60), game('b', 30)), day('2026-10-26', game('b', 5))];

  it('fills the days without a game', () => {
    const list = lastDays(days, new Date(2026, 9, 26, 0, 10), 9);
    expect(list.map((d) => d.iso)).toEqual(['2026-10-18', '2026-10-19', '2026-10-20', '2026-10-21', '2026-10-22', '2026-10-23', '2026-10-24', '2026-10-25', '2026-10-26']);
    expect(list.map((d) => d.seconds / 60)).toEqual([10, 20, 0, 0, 0, 0, 0, 90, 5]);
  });

  it('has every date once when the clocks change', () => {
    for (const today of [new Date(2026, 2, 30, 23, 59), new Date(2026, 9, 26, 0, 1), new Date(2026, 10, 2, 2, 30)]) {
      const list = lastDays([], today, 30);
      expect(new Set(list.map((d) => d.iso)).size).toBe(30);
      expect(list.at(-1)!.date.getDate()).toBe(today.getDate());
    }
  });

  it('starts the week on Monday, also on a Sunday', () => {
    const week = thisWeek(days, new Date(2026, 9, 25, 23, 30));
    expect([week[0]!.iso, week[6]!.iso]).toEqual(['2026-10-19', '2026-10-25']);
    expect(total(week) / 60).toBe(110);
    expect(total(thisWeek(days, new Date(2026, 9, 26, 0, 30))) / 60).toBe(5);
  });

  it('ranks the games of all days', () => {
    expect(ranking(lastDays(days, new Date(2026, 9, 26), 9)).map((g) => [g.name, g.seconds / 60])).toEqual([['A', 90], ['B', 35]]);
    expect(ranking([])).toEqual([]);
  });
});

it('puts games without a place of their own together', () => {
  const games = [game('a', 3), game('b', 2), game('c', 1)];
  expect(shares(games, ['b', 'x']).map((s) => s / 60)).toEqual([2, 0, 4]);
  expect(shares([], ['b'])).toEqual([0, 0]);
});

it('draws one to four lines with a round distance, and the last one above everything', () => {
  for (let minutes = 0; minutes <= 25 * 60; minutes += 7) {
    const lines = axisLines(minutes * 60);
    expect(lines.length).toBeGreaterThan(0);
    expect(lines.length).toBeLessThanOrEqual(minutes > 24 * 60 ? 5 : 4);
    expect(lines.at(-1)).toBeGreaterThanOrEqual(minutes * 60);
  }
  expect(axisLines(187 * 60).map((s) => plain(duration(s)))).toEqual(['1 h', '2 h', '3 h', '4 h']);
  expect(axisLines(0).map((s) => plain(duration(s)))).toEqual(['15 min']);
});

it('takes file names and no paths', () => {
  expect(['game.exe', ' My Game.EXE ', 'Kart Fever', 'v1.2'].map(programName)).toEqual(['game.exe', 'my game.exe', 'kart fever.exe', 'v1.2.exe']);
  expect(['', '.exe', 'C:\\Games\\game.exe', 'games/game.exe', 'a*.exe', '"game.exe"'].map(programName)).toEqual(Array(6).fill(null));
});
