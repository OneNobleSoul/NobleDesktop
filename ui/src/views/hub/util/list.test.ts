import { expect, it } from 'vitest';
import { moveItem } from './list';

it('moves an item and leaves the source alone', () => {
  const list = ['a', 'b', 'c'];
  expect(moveItem(list, 0, 2)).toEqual(['b', 'c', 'a']);
  expect(moveItem(list, 2, 0)).toEqual(['c', 'a', 'b']);
  expect(moveItem(list, 0, 9)).toEqual(['b', 'c', 'a']);
  expect(moveItem(list, 1, -4)).toEqual(['b', 'a', 'c']);
  expect(moveItem(list, 7, 0)).toEqual(list);
  expect(list).toEqual(['a', 'b', 'c']);
});
