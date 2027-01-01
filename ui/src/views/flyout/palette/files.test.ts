import { describe, expect, it } from 'vitest';
import type { FileHit, FileKind } from '$lib/types';
import { changed, isDouble, kindOf, mark, place, shownName, sizeOf, wordsOf } from './files';

const HOME = 'C:\\Users\\Demo\\';
const file = (path: string, kind: FileKind = 'document', modifiedAt = 0): FileHit => ({ name: path.split('\\').pop()!, path: HOME + path, kind, size: 2048, modifiedAt });
/** The marked parts of a name. */
const marked = (name: string, query: string) => mark(name, wordsOf(query)).ranges.map(([from, to]) => name.slice(from, to));

describe('mark', () => {
  it('compares like the index does', () => {
    expect(marked('Küche Maße.pdf', 'kueche masse')).toEqual(['Küche', 'Maße']);
    expect(marked('kueche.pdf', 'KÜCHE')).toEqual(['kueche']);
    expect(marked('Café_Crème.jpg', 'creme cafe')).toEqual(['Café', 'Crème']);
  });
  it('keeps separate accents and signs outside the basic plane together', () => {
    expect(marked('Mo\u0308we.jpg', 'möwe')).toEqual(['Mo\u0308we']);
    expect(marked('🎉🎉 Fest.png', 'fest')).toEqual(['Fest']);
  });
  it('prefers the start of a word over a hit inside of one', () => {
    expect(mark('Umbau Bau.docx', ['bau']).ranges).toEqual([[6, 9]]);
    expect(mark('Umbau.docx', ['bau']).ranges).toEqual([[2, 5]]);
  });
  it('joins hits that overlap and names the words it did not find', () => {
    expect(mark('Rechnung 0317.pdf', ['rech', 'rechnung', 'steuer'])).toEqual({ ranges: [[0, 8]], rest: ['steuer'] });
    expect(mark('', ['a'])).toEqual({ ranges: [], rest: ['a'] });
  });
  it('splits a query where the index does', () => {
    expect(wordsOf('  Straßen_fest-2026 ')).toEqual(['strassen', 'fest', '2026']);
    expect(wordsOf(' _- ')).toEqual([]);
  });
});

describe('a result', () => {
  it('hides the ending of links, but not of folders and files', () => {
    expect(shownName(file('Spotify.lnk', 'other'))).toBe('Spotify');
    expect(shownName(file('Alt.lnk', 'folder'))).toBe('Alt.lnk');
    expect(shownName(file('Brief.docx'))).toBe('Brief.docx');
  });
  it('is left out when the program behind the link is listed already', () => {
    const programs = new Set(['spotify']);
    expect(isDouble(file('Spotify.lnk', 'other'), programs)).toBe(true);
    expect(isDouble(file('Spotify.pdf'), programs)).toBe(false);
    expect(isDouble(file('Signal.lnk', 'other'), programs)).toBe(false);
  });
  it('shows the time today, the day this year and the year before that', () => {
    const now = new Date(2026, 5, 15, 12).getTime();
    const at = (...date: [number, number, number, number]) => changed(file('a', 'document', new Date(...date).getTime()), now);
    expect(at(2026, 5, 15, 9)).toMatch(/9.*00/);
    expect(at(2026, 5, 14, 9)).toMatch(/14/);
    expect(at(2026, 5, 14, 9)).not.toMatch(/2026/);
    expect(at(2025, 5, 15, 9)).toMatch(/2025/);
    expect(changed(file('a'), now)).toBe('');
  });
  it('has no size when it is a folder', () => {
    expect(sizeOf(file('Steuer', 'folder'))).toBe('');
    expect(sizeOf(file('a.pdf'))).toMatch(/2/);
  });
  it('names the way from the searched folder, shortened in the middle', () => {
    expect(place(file('Documents\\Steuer\\a.pdf'), [`${HOME}Documents`])).toMatch(/› Steuer$/);
    const deep = place(file(`Documents\\${'Ein langer Ordnername\\'.repeat(6)}Ziel\\a.pdf`), [`${HOME}Documents`]);
    expect(deep.length).toBeLessThanOrEqual(58);
    expect(deep).toMatch(/Ziel$/);
  });
});

it('leaves files without folders to the palette, because the index knows no such kind', () => {
  expect([kindOf('all'), kindOf('files'), kindOf('folder'), kindOf('image')]).toEqual([null, null, 'folder', 'image']);
});
