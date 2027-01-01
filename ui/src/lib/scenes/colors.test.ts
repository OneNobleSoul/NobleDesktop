import { describe, expect, it } from 'vitest';
import type { Palette } from '../types';
import { COLOR_NAMES, mixColor, sceneColors, seedVector } from './colors';

const dark: Palette = { scheme: 'dark', bg: '#0b1020', surface: '#151c33', text: '#eef2ff', muted: '#97a3c7', accent: '#6ee7c7', accent2: '#8b7bff' };
const light: Palette = { scheme: 'light', bg: '#f1e7d8', surface: '#fffaf0', text: '#2c231d', muted: '#6a5a4d', accent: '#c44a2a', accent2: '#2f6f7a' };

type Name = (typeof COLOR_NAMES)[number];
const read = (p: Palette, name: Name): number[] => {
  const i = COLOR_NAMES.indexOf(name) * 3;
  return [...sceneColors(p).slice(i, i + 3)];
};
const luma = ([r, g, b]: number[]): number => 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;

describe('sceneColors', () => {
  it('fills one vector per name with values between 0 and 1', () => {
    for (const palette of [dark, light]) {
      const all = sceneColors(palette);
      expect(all).toHaveLength(COLOR_NAMES.length * 3);
      expect(all.every((v) => v >= 0 && v <= 1)).toBe(true);
    }
  });

  it('converts sRGB to linear light', () => {
    const [r] = read({ ...dark, bg: '#808080' }, 'cBg');
    expect(r).toBeCloseTo(0.2159, 3);
  });

  it('keeps the order of depth in both schemes: silhouettes dark, glow bright', () => {
    for (const palette of [dark, light]) {
      expect(luma(read(palette, 'cDeep'))).toBeLessThan(luma(read(palette, 'cHaze')));
      expect(luma(read(palette, 'cHaze'))).toBeLessThan(luma(read(palette, 'cGlow')));
    }
  });

  it('gives the greener accent to the leaves, whichever slot it has', () => {
    const swapped = { ...light, accent: light.accent2, accent2: light.accent };
    expect(read(light, 'cLeaf')).toEqual(read(light, 'cAccent2'));
    expect(read(swapped, 'cLeaf')).toEqual(read(light, 'cLeaf'));
    expect(read(swapped, 'cPetal')).toEqual(read(light, 'cPetal'));
  });
});

describe('mixColor', () => {
  it('returns the ends unchanged', () => {
    expect(mixColor([0.25, 0, 1], [1, 1, 1], 0)).toEqual([0.25, 0, 1]);
    expect(mixColor([0.25, 0, 1], [1, 1, 0.25], 1)).toEqual([1, 1, 0.25]);
  });
});

describe('seedVector', () => {
  it('always gives the same numbers for a seed', () => {
    expect(seedVector(7)).toEqual(seedVector(7));
  });

  it('gives unrelated numbers in 0..1 for neighbouring seeds', () => {
    const [a, b] = [seedVector(1), seedVector(2)];
    expect([...a, ...b].every((v) => v >= 0 && v < 1)).toBe(true);
    expect(new Set([...a, ...b]).size).toBe(8);
  });
});
