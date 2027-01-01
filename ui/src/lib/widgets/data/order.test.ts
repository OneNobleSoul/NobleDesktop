import { expect, it } from 'vitest';
import type { Task } from '../../types';
import { reorder, sortTasks } from './order';

const task = (id: string, order: number, done = false, doneAt = 0): Task => ({ id, title: id, order, done, doneAt, due: '', createdAt: 0 });

it('sorts open tasks before completed ones', () => {
  const list = [task('done early', 1, true, 5), task('b', 2), task('done late', 3, true, 9), task('a', 1)];
  expect(sortTasks(list).map((t) => t.id)).toEqual(['a', 'b', 'done late', 'done early']);
});

it('saves only the moved task when there is room', () => {
  const list = [task('a', 1), task('b', 2), task('c', 3)];
  expect(reorder(list, 2, 0)).toEqual([{ id: 'c', order: 0 }]);
  expect(reorder(list, 0, 2)).toEqual([{ id: 'a', order: 4 }]);
  expect(reorder(list, 0, 1)).toEqual([{ id: 'a', order: 2.5 }]);
  expect(reorder(list, 1, 1)).toEqual([]);
  expect(reorder(list, 0, 3)).toEqual([]);
});

it('numbers everything again when two neighbours share a place', () => {
  const list = [task('a', 1), task('b', 1), task('c', 1)];
  expect(reorder(list, 2, 1)).toEqual([{ id: 'a', order: 1 }, { id: 'c', order: 2 }, { id: 'b', order: 3 }]);
});
