import { describe, expect, it } from 'vitest';
import { createSlots, magnify, maxGrowth, type Slots } from './magnify';

const SLOT = 54;
const row = (n: number, fixed: number[] = []): Slots => {
  const s = createSlots(n);
  for (let i = 0; i < n; i++) {
    s.start[i] = i * SLOT;
    s.size[i] = SLOT;
    if (fixed.includes(i)) s.grows[i] = 0;
  }
  return s;
};
const edges = (s: Slots, i: number) => {
  const centre = s.start[i]! + s.size[i]! / 2 + s.shift[i]!;
  const half = (s.size[i]! * s.scale[i]!) / 2;
  return [centre - half, centre + half] as const;
};

describe('magnify', () => {
  it('keeps the point under the pointer in place', () => {
    const s = row(9);
    for (let at = 0; at <= 9 * SLOT; at += 7) {
      magnify(s, at, 1, 1.5, 140);
      const i = Math.min(8, Math.floor(at / SLOT));
      const [from, to] = edges(s, i);
      expect(from + ((at - s.start[i]!) / SLOT) * (to - from)).toBeCloseTo(at, 6);
    }
  });
  it('leaves neither gaps nor overlaps', () => {
    const s = row(9, [4]);
    magnify(s, 200, 1, 1.6, 140);
    for (let i = 1; i < 9; i++) expect(edges(s, i)[0]).toBeCloseTo(edges(s, i - 1)[1], 6);
    expect(-s.before).toBeCloseTo(edges(s, 0)[0], 6);
    expect(9 * SLOT + s.after).toBeCloseTo(edges(s, 8)[1], 6);
  });
  it('moves without jumps', () => {
    const s = row(9);
    magnify(s, 100, 1, 1.5, 140);
    const previous = Float64Array.from(s.shift);
    for (let at = 101; at < 400; at++) {
      magnify(s, at, 1, 1.5, 140);
      for (let i = 0; i < 9; i++) expect(Math.abs(s.shift[i]! - previous[i]!)).toBeLessThan(1.6);
      previous.set(s.shift);
    }
  });
  it('rests at amount 0 and does not scale fixed parts', () => {
    const s = row(5, [2]);
    magnify(s, 120, 0, 1.5, 140);
    expect([...s.scale]).toEqual([1, 1, 1, 1, 1]);
    expect([...s.shift].every((n) => Math.abs(n) < 1e-9)).toBe(true);
    magnify(s, 135, 1, 1.5, 140);
    expect(s.scale[2]).toBe(1);
  });
  it('never needs more room than promised', () => {
    const s = row(20);
    const room = maxGrowth(SLOT, 1.5, 140);
    for (let at = 0; at <= 20 * SLOT; at += 3) {
      magnify(s, at, 1, 1.5, 140);
      expect(Math.max(s.before, s.after)).toBeLessThanOrEqual(room);
    }
  });
});
