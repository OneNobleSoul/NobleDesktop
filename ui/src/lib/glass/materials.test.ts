import { describe, expect, it } from 'vitest';
import { builtinLooks } from '../looks';
import { MATERIALS } from '../types';
import { BLACK, contrastOf, mixRgb, WHITE, type Range, type Rgb } from './color';
import { bodyOf, optics, skinOf, UNKNOWN } from './materials';
import { seeded } from './textures';

const rgb = (value: string): Rgb => value.replace(/[^\d ]/g, '').trim().split(' ').map(Number) as unknown as Rgb;

const BACKDROPS: Record<string, Range> = {
  unknown: UNKNOWN,
  night: [[4, 6, 14], [96, 120, 170]],
  noon: [[120, 140, 120], [252, 250, 240]],
  colourful: [[180, 20, 60], [250, 230, 40]],
};

describe('text on materials', () => {
  const looks = builtinLooks();
  it.each(MATERIALS)('%s keeps at least 4.5:1 in every look, on every picture', (material) => {
    const next = seeded(1);
    for (const { id, appearance } of looks) {
      for (const [name, range] of Object.entries(BACKDROPS)) {
        for (const opacity of [0, 0.5, 1]) {
          const skin = skinOf(material, { palette: appearance.palette, surface: { ...appearance.surface, opacity } }, range);
          const { base, down, up, texture } = bodyOf(material, appearance.palette);
          // Lay the material over random pixels of the picture, the way the browser does.
          for (let n = 0; n < 12; n++) {
            const pixel = mixRgb(range[0], range[1], next());
            const body = mixRgb(pixel, base, skin.opacity);
            const lit = next() < 0.5 ? mixRgb(body, WHITE, (up + texture) * next()) : mixRgb(body, BLACK, (down + texture) * next());
            for (const key of ['--text', '--muted', '--accent', '--accent2']) {
              const got = contrastOf(rgb(skin.vars[key]!), lit);
              expect(got, `${id} on ${name}, opacity ${opacity}, ${key}`).toBeGreaterThanOrEqual(4.5);
            }
          }
        }
      }
    }
  });

  it('keeps the colours of the palette where they are readable', () => {
    const { palette, surface } = looks[0]!.appearance;
    const skin = skinOf('flat', { palette, surface }, UNKNOWN);
    expect(skin.vars['--text']).toBe('rgb(238 242 255)');
    expect(skin.vars['--accent']).toBe('rgb(110 231 199)');
    expect(skin.opacity).toBe(1);
  });

  it('smoke and carbon turn the text light in light looks', () => {
    const light = looks.find((l) => l.appearance.palette.scheme === 'light')!.appearance;
    for (const material of ['smokedGlass', 'carbon'] as const) expect(skinOf(material, light, UNKNOWN).vars['color-scheme']).toBe('dark');
    expect(skinOf('paper', light, UNKNOWN).vars['color-scheme']).toBe('light');
  });

  it('gives clear glass more transparency than frosted glass', () => {
    const look = looks[0]!.appearance;
    const dark: Range = [[0, 0, 0], [30, 34, 50]];
    expect(skinOf('clearGlass', look, dark).opacity).toBeLessThan(skinOf('frostedGlass', look, dark).opacity);
  });

  it('has optics for exactly the see-through materials', () => {
    for (const m of MATERIALS) expect(m in optics).toBe(m.endsWith('Glass'));
  });
});
