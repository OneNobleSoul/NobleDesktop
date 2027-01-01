import { expect, it } from 'vitest';
import type { WidgetInstance } from '$lib/types';
import { putBack } from './undo';

const widget = (id: string, x = 0): WidgetInstance => ({ id, kind: 'clock', monitor: 0, x, y: 0, w: 1, h: 1, config: {} });

it('brings only the removed widget back', () => {
  const now = [widget('a', 0.5), widget('c')];
  expect(putBack(now, widget('b'), 1)).toEqual([widget('a', 0.5), widget('b'), widget('c')]);
  expect(putBack([], widget('b'), 1)).toEqual([widget('b')]);
  expect(putBack(now, widget('a'), 0)).toBe(now);
});
