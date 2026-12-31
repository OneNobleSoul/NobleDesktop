import type { Task } from '../../types';

/** Open tasks first in their own order, then the completed ones, latest first. */
export const sortTasks = (tasks: Task[]): Task[] =>
  [...tasks].sort((a, b) => Number(a.done) - Number(b.done) || (a.done ? b.doneAt - a.doneAt : a.order - b.order || a.createdAt - b.createdAt));

/**
 * Orders that have to be saved after moving an item. Usually this is only the moved one, placed
 * between its neighbours. When there is no room left between them, all get new numbers.
 */
export function reorder(list: Task[], from: number, to: number): { id: string; order: number }[] {
  const moved = list[from];
  if (!moved || from === to || to < 0 || to >= list.length) return [];
  const rest = list.filter((_, i) => i !== from);
  const before = rest[to - 1]?.order;
  const after = rest[to]?.order;
  const order = before === undefined ? (after ?? 0) - 1 : after === undefined ? before + 1 : (before + after) / 2;
  const fits = (before === undefined || before < order) && (after === undefined || order < after);
  if (fits) return [{ id: moved.id, order }];
  rest.splice(to, 0, moved);
  return rest.map((t, i) => ({ id: t.id, order: i + 1 }));
}
