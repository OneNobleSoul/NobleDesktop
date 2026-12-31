import { expect, it } from 'vitest';
import type { Task } from '$lib/types';
import { todaysTasks, upcomingTasks } from './tasks';

const task = (id: string, over: Partial<Task>): Task => ({ id, title: id, done: false, due: '', order: 0, createdAt: 0, doneAt: 0, ...over });
const list = [
  task('later', { due: '2026-06-03' }), task('soon', { due: '2026-06-02' }), task('late', { due: '2026-05-30', order: 2 }), task('any', { order: 1 }),
  task('doneNow', { done: true, doneAt: 500 }), task('doneBefore', { done: true, doneAt: 50 }),
];

it('splits today from later', () => {
  expect(todaysTasks(list, '2026-06-01', 100).map((t) => t.id)).toEqual(['any', 'late', 'doneNow']);
  expect(upcomingTasks(list, '2026-06-01').map((t) => t.id)).toEqual(['soon', 'later']);
});
