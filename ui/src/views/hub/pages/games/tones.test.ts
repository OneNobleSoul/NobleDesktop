import { expect, it } from 'vitest';
import { builtinLooks } from '$lib/looks';
import { contrast, parseHex } from '$lib/theme';
import { gameTones } from './tones';

const distance = (a: string, b: string) => Math.hypot(...parseHex(a).map((v, i) => v - parseHex(b)[i]!));

it('gives every look colours that can be told apart, also by their brightness', () => {
  for (const { id, appearance: { palette } } of builtinLooks()) {
    const tones = gameTones(palette);
    for (const [i, tone] of tones.entries()) {
      expect(tone, id).toMatch(/^#[0-9a-f]{6}$/);
      expect(contrast(tone, palette.surface), `${id} ${i}`).toBeGreaterThan(i < 3 ? 2.9 : 1.9);
      for (const other of tones.slice(i + 1)) {
        expect(contrast(tone, other), `${id} ${tone} ${other}`).toBeGreaterThan(1.3);
        expect(distance(tone, other), `${id} ${tone} ${other}`).toBeGreaterThan(40);
      }
    }
  }
});

it('keeps the accent of the look when it can be seen', () => {
  const { palette } = builtinLooks().find((look) => look.id === 'nordlicht')!.appearance;
  expect(gameTones(palette)[0]).toBe(palette.accent);
  expect(gameTones({ ...palette, accent: palette.surface })[0]).not.toBe(palette.surface);
});
