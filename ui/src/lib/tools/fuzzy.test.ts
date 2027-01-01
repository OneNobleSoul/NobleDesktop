import { describe, expect, it } from 'vitest';
import { fold, fuzzy, highlight } from './fuzzy';

const score = (q: string, t: string) => fuzzy(q, t)?.score ?? -1;

describe('fuzzy', () => {
  it('keeps the length when it folds accents', () => {
    expect(fold('Über Größe')).toBe('uber große');
    expect(fold('İß😀').length).toBe('İß😀'.length);
  });
  it('ranks beginning over word start over inside over loose letters', () => {
    const order = [score('co', 'Code'), score('co', 'VS Code'), score('od', 'VS Code'), score('vc', 'VS Code')];
    expect([...order].sort((a, b) => b - a)).toEqual(order);
    expect(order.every((n) => n > 0)).toBe(true);
  });
  it('finds initials', () => {
    expect(fuzzy('vsc', 'Visual Studio Code')?.ranges).toEqual([[0, 1], [7, 8], [14, 15]]);
  });
  it('accepts words in any order and without umlauts', () => {
    expect(fuzzy('code vis', 'Visual Studio Code')).not.toBeNull();
    expect(fuzzy('uber', 'Über NobleDesktop')).not.toBeNull();
  });
  it('rejects scattered letters', () => {
    expect(fuzzy('xyz', 'Visual Studio Code')).toBeNull();
    expect(fuzzy('ioe', 'Visual Studio Code')).toBeNull();
    expect(fuzzy('z', 'Notes')).toBeNull();
  });
  it('matches everything with an empty query', () => {
    expect(fuzzy('  ', 'Notes')).toEqual({ score: 0, ranges: [] });
  });
  it('highlights ranges', () => {
    expect(highlight('VS Code', [[3, 5]])).toEqual([{ text: 'VS ', hit: false }, { text: 'Co', hit: true }, { text: 'de', hit: false }]);
  });
});
