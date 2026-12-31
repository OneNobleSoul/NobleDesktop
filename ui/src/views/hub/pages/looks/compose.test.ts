import { describe, expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import type { Look } from '$lib/types';
import { compose, matches, newLookId, tagList } from './compose';

const base = defaultSettings().appearance;
const look = (over: Partial<Look>): Look => ({ format: 1, id: 'a', name: 'A', description: '', author: '', tags: [], builtin: true, appearance: base, ...over });

describe('compose', () => {
  it('takes the new look and keeps the wanted parts', () => {
    const next = { ...base, surface: { ...base.surface, radius: 0 }, palette: { ...base.palette, accent: '#ff0000' } };
    const result = compose(base, next, ['material']);
    expect(result.surface).toBe(base.surface);
    expect(result.palette.accent).toBe('#ff0000');
    expect(compose(base, next, [])).toEqual(next);
  });
});

describe('matches', () => {
  const forest = look({ name: { de: 'Nebelwald', en: 'Misty forest' }, description: 'Größe', tags: ['dark', 'nature'] });
  it('finds words in any order, language and accent', () => {
    expect(matches(forest, 'forest nebel', '')).toBe(true);
    expect(matches(forest, 'grosse', '')).toBe(false);
    expect(matches(forest, 'große', '')).toBe(true);
    expect(matches(forest, '', 'dark')).toBe(true);
    expect(matches(forest, 'wald', 'light')).toBe(false);
  });
});

describe('tagList', () => {
  it('sorts by use', () => {
    expect(tagList([look({ tags: ['b', 'a'] }), look({ tags: ['a'] }), look({ tags: ['c'] })])).toEqual(['a', 'b', 'c']);
  });
});

describe('newLookId', () => {
  it('builds a readable id that is free', () => {
    expect(newLookId('Mein Größter Look!', [])).toBe('mein-grosster-look');
    expect(newLookId('Look', ['look', 'look-2'])).toBe('look-3');
    expect(newLookId('日本', [])).toBe('look');
    expect(newLookId('x'.repeat(90), [])).toHaveLength(40);
  });
});
