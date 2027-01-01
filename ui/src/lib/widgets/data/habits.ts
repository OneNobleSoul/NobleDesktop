// Habits and their days. Days are local `YYYY-MM-DD` strings.
import { readableOn } from '../../theme';
import type { Habit } from '../../types';
import { addDays, isoDay, parseDay } from './calendar';

/** Id of the habit behind the water widget. */
export const WATER = 'water';
export const WATER_GOAL = 8;
/** Glasses a day to start with. They come to about two litres, however large the glass is. */
export const glassesADay = (ml: number): number => Math.max(1, Math.round((WATER_GOAL * 250) / ml));
/** Blue in every look, until the user picks another colour. */
export const WATER_COLOR = '#6ba6f0';
export const MAX_GOAL = 100;

export const countOn = (habit: Pick<Habit, 'log'>, day: string): number => habit.log[day] ?? 0;
export const isDone = (habit: Pick<Habit, 'log' | 'goal'>, day: string): boolean => countOn(habit, day) >= Math.max(1, habit.goal);

/** One click: one more, and a finished day starts again. */
export const clicked = (count: number, goal: number): number => (count >= Math.max(1, goal) ? 0 : count + 1);

/** The seven days around `today`. */
export function weekOf(today: Date, sundayFirst: boolean): Date[] {
  const lead = (today.getDay() + (sundayFirst ? 0 : 6)) % 7;
  return Array.from({ length: 7 }, (_, i) => addDays(today, i - lead));
}

/** Whole weeks up to the current one, oldest first. */
export const lastWeeks = (today: Date, count: number, sundayFirst: boolean): Date[][] =>
  Array.from({ length: count }, (_, i) => weekOf(addDays(today, (i + 1 - count) * 7), sundayFirst));

/** Finished days in a row. Today only counts once it is finished, but does not break the row before. */
export function streak(habit: Pick<Habit, 'log' | 'goal'>, today: string): number {
  let day = parseDay(today);
  if (!day) return 0;
  if (!isDone(habit, today)) day = addDays(day, -1);
  let days = 0;
  for (; isDone(habit, isoDay(day)); day = addDays(day, -1)) days++;
  return days;
}

export function longestStreak(habit: Pick<Habit, 'log' | 'goal'>): number {
  let best = 0;
  let run = 0;
  let expected = '';
  for (const day of Object.keys(habit.log).filter((d) => isDone(habit, d)).sort()) {
    run = day === expected ? run + 1 : 1;
    best = Math.max(best, run);
    expected = isoDay(addDays(parseDay(day) ?? new Date(NaN), 1));
  }
  return best;
}

export const sortHabits = (habits: readonly Habit[]): Habit[] => [...habits].sort((a, b) => a.order - b.order || a.createdAt - b.createdAt);

/** CSS variables for the colour of a habit: `--tone` and a readable colour for text on it. */
export const toneOf = (color: string): string =>
  color ? `--tone:${color};--on-tone:${readableOn(color)}` : '--tone:var(--accent);--on-tone:var(--on-accent)';
