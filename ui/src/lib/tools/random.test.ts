import { describe, expect, it } from 'vitest';
import { password, passwordBits, randomBelow, uuid7 } from './random';

describe('random', () => {
  it('stays in range and reaches every value', () => {
    const seen = new Set(Array.from({ length: 500 }, () => randomBelow(7)));
    expect([...seen].sort()).toEqual([0, 1, 2, 3, 4, 5, 6]);
  });
  it('contains every chosen kind', () => {
    for (let i = 0; i < 50; i++) {
      const p = password({ length: 8 });
      expect(p).toHaveLength(8);
      expect(p).toMatch(/[a-z]/);
      expect(p).toMatch(/[A-Z]/);
      expect(p).toMatch(/\d/);
      expect(p).toMatch(/[^a-zA-Z0-9]/);
      expect(p).not.toMatch(/[lI1O0]/);
    }
  });
  it('respects the options and sane limits', () => {
    expect(password({ length: 40, symbols: false, upper: false, digits: false })).toMatch(/^[a-z]{40}$/);
    expect(password({ length: 1 })).toHaveLength(4);
    expect(password({ length: 1e9 })).toHaveLength(256);
    expect(password({ length: NaN })).toHaveLength(20);
    expect(password({ lower: false, upper: false, digits: false, symbols: false })).toMatch(/^[a-z]+$/);
  });
  it('estimates the strength', () => {
    expect(passwordBits({ length: 10, upper: false, digits: false, symbols: false, readable: false })).toBe(47);
  });
  it('builds a valid version 7 UUID', () => {
    const id = uuid7(1700000000123);
    expect(id).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    expect(parseInt(id.replace('-', '').slice(0, 12), 16)).toBe(1700000000123);
  });
});
