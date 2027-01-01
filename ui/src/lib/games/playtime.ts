// Time played per day. Everything counts calendar days, so a day with a change of the clocks is one day, too.
import type { Game, PlayedDay } from '../types';
import { addDays, isoDay } from '../widgets/data/calendar';
import { weekOf } from '../widgets/data/habits';

export type Played = Game & { seconds: number };
/** A day of a chart. Days without a game have an empty list. */
export interface ChartDay { date: Date; iso: string; games: Played[]; seconds: number }

/** `2 h 05 min`, `2 h` or `45 min`. The first minute counts from its start. */
export function duration(seconds: number): string {
  const minutes = Math.max(Math.floor(seconds / 60), seconds > 0 ? 1 : 0);
  const h = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (!h) return `${rest}\u00a0min`;
  return rest ? `${h}\u00a0h\u00a0${String(rest).padStart(2, '0')}\u00a0min` : `${h}\u00a0h`;
}

export const total = (list: readonly { seconds: number }[]): number => list.reduce((sum, { seconds }) => sum + seconds, 0);

function fill(days: readonly PlayedDay[], dates: Date[]): ChartDay[] {
  const byDate = new Map(days.map((day) => [day.date, day.games]));
  return dates.map((date) => {
    const iso = isoDay(date);
    const games = byDate.get(iso) ?? [];
    return { date, iso, games, seconds: total(games) };
  });
}

/** The last `count` days including today, the oldest first. */
export const lastDays = (days: readonly PlayedDay[], today: Date, count: number): ChartDay[] =>
  fill(days, Array.from({ length: count }, (_, i) => addDays(today, i + 1 - count)));

/** Monday to Sunday around today. */
export const thisWeek = (days: readonly PlayedDay[], today: Date): ChartDay[] => fill(days, weekOf(today, false));

/** Every game of these days with its sum, the longest first. */
export function ranking(days: readonly ChartDay[]): Played[] {
  const sums = new Map<string, Played>();
  for (const game of days.flatMap((day) => day.games)) {
    const before = sums.get(game.id);
    sums.set(game.id, { ...game, seconds: game.seconds + (before?.seconds ?? 0) });
  }
  return [...sums.values()].sort((a, b) => b.seconds - a.seconds || a.name.localeCompare(b.name));
}

/** The seconds of each of these games, and of all others together as the last number. */
export function shares(games: readonly Played[], ids: readonly string[]): number[] {
  const own = ids.map((id) => games.find((game) => game.id === id)?.seconds ?? 0);
  return [...own, total(games) - own.reduce((a, b) => a + b, 0)];
}

const STEPS = [15, 30, 60, 120, 180, 240, 360].map((minutes) => minutes * 60);

/** Lines of a chart in seconds from the lowest to the top, at most four up to a whole day. */
export function axisLines(longest: number): number[] {
  const step = STEPS.find((s) => s * 4 >= longest) ?? STEPS.at(-1)!;
  return Array.from({ length: Math.max(1, Math.ceil(longest / step)) }, (_, i) => (i + 1) * step);
}

/** The file name as Windows lists it, such as `game.exe`, or null when this cannot be one. */
export function programName(input: string): string | null {
  const name = input.trim().toLowerCase().replace(/\.exe$/, '');
  return !name || /[\\/:*?"<>|]/.test(name) ? null : `${name}.exe`;
}
