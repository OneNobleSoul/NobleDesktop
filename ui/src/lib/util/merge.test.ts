import { describe, expect, it } from 'vitest';
import { mergePatch } from './merge';

describe('mergePatch', () => {
  it('merges nested objects and replaces arrays', () => {
    const base = { a: { b: 1, c: [1, 2] }, d: 'x' };
    expect(mergePatch(base, { a: { c: [3] } })).toEqual({ a: { b: 1, c: [3] }, d: 'x' });
    expect(base.a.c).toEqual([1, 2]);
  });
  it('removes keys set to null', () => {
    expect(mergePatch({ a: 1, b: 2 }, { a: null })).toEqual({ b: 2 });
  });
});
