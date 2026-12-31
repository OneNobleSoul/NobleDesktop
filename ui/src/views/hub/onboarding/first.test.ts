import { expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import type { Look } from '$lib/types';
import { firstLooks } from './first';

const base = defaultSettings().appearance;
const look = (id: string, scheme: 'dark' | 'light', material: Look['appearance']['surface']['material']): Look => ({
  format: 1, id, name: id, description: '', author: '', tags: [], builtin: true,
  appearance: { ...base, palette: { ...base.palette, scheme }, surface: { ...base.surface, material } },
});

it('mixes dark and light looks and materials', () => {
  const all = [look('a', 'dark', 'liquidGlass'), look('b', 'dark', 'liquidGlass'), look('c', 'light', 'paper'), look('d', 'dark', 'carbon')];
  expect(firstLooks(all, 3).map((l) => l.id)).toEqual(['a', 'c', 'd']);
  expect(firstLooks(all).length).toBe(4);
  expect(firstLooks([])).toEqual([]);
});
