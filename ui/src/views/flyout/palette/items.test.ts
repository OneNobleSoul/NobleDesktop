import File from '@lucide/svelte/icons/file';
import { describe, expect, it } from 'vitest';
import { rank, suggest, type ItemKind, type PaletteItem } from './items';
import { addUse } from './recents';

const item = (kind: ItemKind, name: string, extra: Partial<PaletteItem> = {}): PaletteItem => ({ id: `${kind}:${name}`, kind, name, icon: { glyph: File }, run: () => {}, ...extra });
const list = [
  item('app', 'Visual Studio Code'), item('look', 'Nachtschicht'), item('action', 'Nachtlicht einschalten', { keywords: 'night light blaufilter' }),
  item('page', 'Dock'), item('app', 'Docker Desktop'),
];
const names = (query: string, uses = {}) => rank(list, query, uses, 10).map((h) => h.item.name);

describe('rank', () => {
  it('sorts by match, then by kind', () => {
    expect(names('dock')).toEqual(['Dock', 'Docker Desktop']);
    expect(names('nacht')).toEqual(['Nachtlicht einschalten', 'Nachtschicht']);
    expect(names('vsc')).toEqual(['Visual Studio Code']);
  });
  it('finds hidden words without highlighting them', () => {
    const [hit] = rank(list, 'blaufilter', {}, 10);
    expect(hit?.item.name).toBe('Nachtlicht einschalten');
    expect(hit?.ranges).toEqual([]);
  });
  it('prefers what is used often', () => {
    expect(names('nacht', { 'look:Nachtschicht': 3 })[0]).toBe('Nachtschicht');
  });
});

describe('suggest', () => {
  it('shows favourites first and never twice', () => {
    const hits = suggest(list, { 'page:Dock': 1, 'app:Visual Studio Code': 5, gone: 9 }, ['page:Dock', 'look:Nachtschicht'], 5);
    expect(hits.map((h) => h.item.name)).toEqual(['Visual Studio Code', 'Dock', 'Nachtschicht']);
  });
});

describe('addUse', () => {
  it('counts and forgets the rarest entries', () => {
    expect(addUse({ a: 1 }, 'a')).toEqual({ a: 2 });
    const many = Object.fromEntries(Array.from({ length: 60 }, (_, i) => [`k${i}`, i + 2]));
    const next = addUse(many, 'new');
    expect(Object.keys(next)).toHaveLength(60);
    expect(next.new).toBe(1);
    expect(next.k0).toBeUndefined();
  });
});
