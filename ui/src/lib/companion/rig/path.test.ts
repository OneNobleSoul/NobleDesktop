import { describe, expect, it } from 'vitest';
import { at, Chain, closed, joint, outline } from './path';

const numbers = (d: string) => (d.match(/-?\d+(\.\d+)?/g) ?? []).map(Number);

describe('chain', () => {
  const line = new Chain(3).add(0, 0, 5).add(10, 0, 5).add(20, 0, 5);

  it('runs through its points with a normal of length one', () => {
    const s = { ...at(line, 0.5) };
    expect(s.x).toBeCloseTo(10);
    expect(s.r).toBeCloseTo(5);
    expect(Math.hypot(s.nx, s.ny)).toBeCloseTo(1);
    expect(s.ny).toBeCloseTo(1);
  });

  it('draws a closed outline around the radius', () => {
    const d = outline(line);
    expect(d.startsWith('M') && d.endsWith('Z')).toBe(true);
    expect(numbers(d).every(Number.isFinite)).toBe(true);
    expect(d).toContain('A5 5');
  });

  it('ends flat when it is cut', () => {
    expect(outline(line).match(/A/g)).toHaveLength(2);
    expect(outline(line, 0.5, 1, 0, true).match(/A/g)).toHaveLength(1);
  });
});

it('closes a smooth curve', () => {
  const d = closed([0, 0, 10, 0, 10, 10, 0, 10]);
  expect(d.match(/C/g)).toHaveLength(4);
  expect(d.endsWith('0 0Z')).toBe(true);
});

describe('joint', () => {
  it('keeps the bone lengths', () => {
    const j = { ...joint(0, 0, 0, 30, 20, 20, 1) };
    expect(Math.hypot(j.x, j.y)).toBeCloseTo(20);
    expect(Math.hypot(j.x, j.y - 30)).toBeCloseTo(20);
  });
  it('bends to the other side', () => {
    const a = { ...joint(0, 0, 0, 30, 20, 20, 1) };
    const b = { ...joint(0, 0, 0, 30, 20, 20, -1) };
    expect(a.x).toBeCloseTo(-b.x);
  });
  it('stretches when the target is out of reach', () => {
    const j = { ...joint(0, 0, 0, 100, 20, 20, 1) };
    expect(j.x).toBeCloseTo(0, 0);
    expect(j.y).toBeCloseTo(50);
  });
});
