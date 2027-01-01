import { describe, expect, it } from 'vitest';
import { targetIndex } from './sorter';

describe('targetIndex', () => {
  it('changes place after half a slot', () => {
    expect(targetIndex(2, 20, 50, 5)).toBe(2);
    expect(targetIndex(2, 26, 50, 5)).toBe(3);
    expect(targetIndex(2, -80, 50, 5)).toBe(0);
  });
  it('stays inside the list', () => {
    expect(targetIndex(2, 900, 50, 5)).toBe(4);
    expect(targetIndex(2, -900, 50, 5)).toBe(0);
  });
});
