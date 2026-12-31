import { describe, expect, it } from 'vitest';
import { parseColor, toHex, toHsl, toOklch, toRgb } from './color';

describe('color', () => {
  it('reads the usual notations', () => {
    const teal = { r: 110, g: 231, b: 199, a: 1 };
    expect(parseColor('#6ee7c7')).toEqual(teal);
    expect(parseColor('#6EE7C7FF')).toEqual(teal);
    expect(parseColor('rgb(110, 231, 199)')).toEqual(teal);
    expect(parseColor('rgb(110 231 199 / 50%)')).toEqual({ ...teal, a: 0.5 });
    expect(parseColor('#fff')).toEqual({ r: 255, g: 255, b: 255, a: 1 });
    expect(parseColor('hsl(120, 100%, 25%)')).toEqual({ r: 0, g: 128, b: 0, a: 1 });
    expect(parseColor('hsl(-240deg 100% 25%)')).toEqual({ r: 0, g: 128, b: 0, a: 1 });
  });
  it('refuses the rest', () => {
    for (const text of ['#12', '#12345', '#ggg', 'rgb(1,2)', 'rgb(a b c)', 'red', 'fff', '']) expect(parseColor(text)).toBeNull();
  });
  it('writes the usual notations', () => {
    const c = parseColor('#6ee7c7')!;
    expect(toHex(c)).toBe('#6ee7c7');
    expect(toRgb(c)).toBe('rgb(110 231 199)');
    expect(toHsl(c)).toBe('hsl(164 72% 67%)');
    expect(toHex({ ...c, a: 0.5 })).toBe('#6ee7c780');
    expect(toHsl(parseColor('#808080')!)).toBe('hsl(0 0% 50%)');
  });
  it('matches the CSS values for OKLCH', () => {
    expect(toOklch(parseColor('#ff0000')!)).toBe('oklch(62.8% 0.258 29.2)');
    expect(toOklch(parseColor('#ffffff')!)).toBe('oklch(100% 0 0)');
  });
});
