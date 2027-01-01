import { expect, it } from 'vitest';
import { MODULES } from '$lib/types';
import { moduleInfos } from './modules';

it('describes every module once', () => {
  expect(moduleInfos.map((m) => m.id)).toEqual([...MODULES]);
});
