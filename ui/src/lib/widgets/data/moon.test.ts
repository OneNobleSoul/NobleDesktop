import { describe, expect, it } from 'vitest';
import { elongation, illumination, litPath, moonPhase, nextPhase } from './moon';

const HOUR = 36e5;
const near = (ms: number, iso: string) => expect(Math.abs(ms - Date.parse(iso)) / HOUR, new Date(ms).toISOString()).toBeLessThan(1.5);

describe('moon', () => {
  it('finds known new and full moons', () => {
    near(nextPhase(Date.parse('2000-01-01T00:00Z'), 0), '2000-01-06T18:14Z');
    near(nextPhase(Date.parse('2026-08-01T00:00Z'), 0), '2026-08-12T17:37Z');
    near(nextPhase(Date.parse('2026-08-13T00:00Z'), 180), '2026-08-28T04:18Z');
  });

  it('always returns a moment in the future', () => {
    let t = Date.parse('2026-01-01T00:00Z');
    for (let i = 0; i < 24; i++) {
      const next = nextPhase(t, 180);
      expect(next).toBeGreaterThan(t);
      expect((next - t) / 864e5).toBeLessThan(31);
      t = next + 1;
    }
  });

  it('names the phases', () => {
    expect(moonPhase(0)).toBe('new');
    expect(moonPhase(358)).toBe('new');
    expect(moonPhase(45)).toBe('waxingCrescent');
    expect(moonPhase(90)).toBe('firstQuarter');
    expect(moonPhase(180)).toBe('full');
    expect(moonPhase(225)).toBe('waningGibbous');
    expect(moonPhase(340)).toBe('waningCrescent');
  });

  it('lights the disc', () => {
    expect(illumination(0)).toBeCloseTo(0);
    expect(illumination(90)).toBeCloseTo(0.5);
    expect(illumination(elongation(Date.parse('2026-08-28T04:18Z')))).toBeGreaterThan(0.99);
  });

  it('draws the bright side: right while waxing, left while waning', () => {
    expect(litPath(45, 40)).toBe('M0 -40A40 40 0 0 1 0 40A28.28 40 0 0 0 0 -40Z');
    expect(litPath(135, 40)).toBe('M0 -40A40 40 0 0 1 0 40A28.28 40 0 0 1 0 -40Z');
    expect(litPath(225, 40)).toBe('M0 -40A40 40 0 0 0 0 40A28.28 40 0 0 0 0 -40Z');
    expect(litPath(315, 40)).toBe('M0 -40A40 40 0 0 0 0 40A28.28 40 0 0 1 0 -40Z');
  });
});
