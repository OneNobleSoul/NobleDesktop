import { describe, expect, it } from 'vitest';
import { contrast } from '../theme';
import { BLACK, channels, contrastOf, coverFor, covered, legible, mixRgb, toRgb, WHITE, worstContrast } from './color';

describe('colour math', () => {
  it('agrees with the hex version in theme.ts', () => {
    expect(contrastOf(BLACK, WHITE)).toBeCloseTo(21);
    expect(contrastOf(toRgb('#3a7bd5'), toRgb('#f4f4f0'))).toBeCloseTo(contrast('#3a7bd5', '#f4f4f0'), 8);
  });
  it('mixes like a layer with alpha', () => {
    expect(mixRgb(BLACK, WHITE, 0.5)).toEqual([127.5, 127.5, 127.5]);
    expect(channels(mixRgb(BLACK, WHITE, 0.5))).toBe('128 128 128');
  });
  it('knows that nothing is readable on a range around the colour itself', () => {
    expect(worstContrast([128, 128, 128], [BLACK, WHITE])).toBe(1);
    expect(worstContrast(WHITE, [BLACK, [40, 40, 40]])).toBeCloseTo(contrastOf(WHITE, [40, 40, 40]));
  });
  it('leaves readable colours alone and fixes the others', () => {
    const dark = [toRgb('#101014'), toRgb('#1c1c24')] as const;
    expect(legible(toRgb('#eeeeee'), dark, 4.5)).toEqual(toRgb('#eeeeee'));
    const fixed = legible(toRgb('#5a3030'), dark, 4.5);
    expect(worstContrast(fixed, dark)).toBeGreaterThanOrEqual(4.5);
    expect(fixed[0]).toBeGreaterThan(fixed[1]);
  });
  it('covers a bright picture more than a dark one', () => {
    const text = toRgb('#eef2ff');
    const tint = toRgb('#151c33');
    const night = coverFor(text, tint, [BLACK, [40, 40, 60]], 0, 6, 0.2);
    const snow = coverFor(text, tint, [[200, 200, 200], WHITE], 0, 6, 0.2);
    expect(night).toBe(0.2);
    expect(snow).toBeGreaterThan(0.6);
    expect(worstContrast(text, covered([[200, 200, 200], WHITE], tint, snow, 0))).toBeGreaterThanOrEqual(6);
  });
});
