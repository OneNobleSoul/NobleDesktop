import { expect, it } from 'vitest';
import { widgetDefs } from '$lib/widgets/registry';
import { sketches, sketchOf } from './sketch';

it('draws every widget and survives unknown ones', () => {
  for (const { kind } of widgetDefs) expect(sketches, kind).toHaveProperty(kind);
  expect(sketchOf('from-the-future')).toBe('list');
});
