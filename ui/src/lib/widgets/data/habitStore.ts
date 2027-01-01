import { items } from '../../ipc';
import type { Habit } from '../../types';
import { countOn, WATER, WATER_COLOR } from './habits';

const store = items('habits');
const MAX_COUNT = 999;
let tail: Promise<unknown> = Promise.resolve();

/**
 * Changes how often something was done on a day. Changes run one after another and on the stored
 * data, so quick clicks add up. `fresh` is what a habit starts with that does not exist yet.
 */
export function changeDay(id: string, day: string, next: (count: number, goal: number) => number, fresh?: Partial<Habit>): Promise<void> {
  const change = tail.then(async () => {
    const stored = (await store.list()).find((h) => h.id === id);
    const habit = stored ?? fresh;
    if (!habit) return;
    const log = habit.log ?? {};
    const count = Math.round(next(countOn({ log }, day), habit.goal ?? 1));
    await store.save({ ...(stored ? undefined : fresh), id, log: { ...log, [day]: Math.min(MAX_COUNT, Math.max(0, count)) } });
  });
  tail = change.catch(() => {});
  return change;
}

/** Drinking water becomes a habit with the first glass. `goal` is what it starts with. */
export const changeWater = (day: string, title: string, goal: number, next: (count: number) => number): Promise<void> =>
  changeDay(WATER, day, next, { title, icon: 'drop', color: WATER_COLOR, goal });
