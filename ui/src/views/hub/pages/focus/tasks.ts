import type { Task } from '$lib/types';
import { sortTasks } from '$lib/widgets/data/order';

/** Tasks for today: due, overdue or without a date, plus what was completed today. */
export function todaysTasks(tasks: Task[], today: string, startOfDay: number): Task[] {
  return sortTasks(tasks.filter((t) => (t.done ? t.doneAt >= startOfDay : !t.due || t.due <= today)));
}

export const upcomingTasks = (tasks: Task[], today: string): Task[] =>
  tasks.filter((t) => !t.done && t.due > today).sort((a, b) => a.due.localeCompare(b.due) || a.order - b.order);
