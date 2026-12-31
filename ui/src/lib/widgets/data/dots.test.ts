import { describe, expect, it } from 'vitest';
import { dotText, ROWS } from './dots';

const draw = (text: string): string[] => {
  const { columns, lit } = dotText(text);
  return Array.from({ length: ROWS }, (_, row) => lit.slice(row * columns, (row + 1) * columns).map((on) => (on ? '#' : '.')).join(''));
};

describe('dotText', () => {
  it('draws digits and the colon with a gap between them', () => {
    expect(draw('1:7')).toEqual([
      '..#.....#####',
      '.##.........#',
      '..#...#....#.',
      '..#.......#..',
      '..#...#..#...',
      '..#......#...',
      '.###.....#...',
    ]);
  });
  it('keeps its size while the time changes', () => {
    const all = Array.from({ length: 10 }, (_, d) => dotText(`${d}${d}:${d}${d}`));
    expect(new Set(all.map((d) => d.columns))).toEqual(new Set([25]));
    expect(new Set(all.map((d) => d.lit.join())).size).toBe(10);
  });
  it('leaves room for a missing digit', () => {
    expect(dotText(' 9').columns).toBe(11);
    expect(dotText(' x').lit).not.toContain(true);
    expect(dotText('')).toEqual({ columns: 0, lit: [] });
  });
});
