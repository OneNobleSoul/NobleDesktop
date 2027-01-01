import { describe, expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { contrast } from '$lib/theme';
import { contrastProblems, mainColors, paletteFrom, readable, toHex, toHsl, withContrast } from './color';

const palette = defaultSettings().appearance.palette;

describe('hsl', () => {
  it('survives the way there and back', () => {
    for (const hex of ['#6ee7c7', '#8b7bff', '#000000', '#ffffff', '#123456', '#ff0000']) expect(toHex(toHsl(hex))).toBe(hex);
  });
});

describe('contrast', () => {
  it('leaves readable colours alone and moves others just enough', () => {
    expect(withContrast('#ffffff', '#000000', 4.5)).toBe('#ffffff');
    const fixed = withContrast('#333366', '#101020', 4.5);
    expect(contrast(fixed, '#101020')).toBeGreaterThanOrEqual(4.5);
    expect(contrast(fixed, '#101020')).toBeLessThan(5.2);
    expect(contrast(withContrast('#dddd99', '#ffffff', 4.5), '#ffffff')).toBeGreaterThanOrEqual(4.5);
  });
  it('finds and solves problems', () => {
    expect(contrastProblems(palette)).toEqual([]);
    const bad = { ...palette, text: '#223', muted: '#2a3040', accent: '#1c2740' };
    expect(contrastProblems({ ...bad, text: '#222233' }).map((x) => x.id)).toEqual(['text', 'muted', 'accent']);
    expect(contrastProblems(readable({ ...bad, text: '#222233' }))).toEqual([]);
  });
});

describe('paletteFrom', () => {
  it('is readable in both schemes for any hue', () => {
    for (let h = 0; h < 360; h += 30) {
      for (const scheme of ['dark', 'light'] as const) {
        const p = paletteFrom(toHex({ h, s: 0.9, l: 0.5 }), toHex({ h: h + 60, s: 0.2, l: 0.9 }), scheme);
        expect(contrastProblems(p)).toEqual([]);
        expect(p.scheme).toBe(scheme);
      }
    }
  });
});

describe('mainColors', () => {
  const pixels = (...areas: [number, number, number, number][]) => new Uint8ClampedArray(areas.flatMap(([r, g, b, n]) => Array.from({ length: n }, () => [r, g, b, 255]).flat()));
  it('prefers colour over grey and finds a second hue', () => {
    const found = mainColors(pixels([30, 30, 32, 800], [230, 60, 40, 120], [30, 90, 220, 60]));
    expect(toHsl(found.accent).h).toBeLessThan(20);
    expect(toHsl(found.accent2).h).toBeGreaterThan(200);
    expect(found.scheme).toBe('dark');
  });
  it('copes with grey and empty pictures', () => {
    expect(mainColors(pixels([200, 200, 200, 50])).scheme).toBe('light');
    expect(mainColors(new Uint8ClampedArray()).accent).toMatch(/^#/);
  });
});
