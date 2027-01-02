import File from '@lucide/svelte/icons/file';
import { describe, expect, it } from 'vitest';
import { distinct, rank, suggest, type ItemKind, type PaletteItem } from './items';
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
  it('marks chance hits, so files with a real match can go first', () => {
    const weak = (query: string, uses = {}) => rank(list, query, uses, 10).filter((h) => h.weak).map((h) => h.item.name);
    expect(weak('nacht')).toEqual([]);
    expect(weak('vsc')).toEqual([]);
    expect(weak('ncht')).toContain('Nachtschicht');
    expect(weak('ncht', { 'look:Nachtschicht': 1 })).not.toContain('Nachtschicht');
  });
  it('never puts a look before files, and only finds it by its name', () => {
    const looks = [
      item('look', 'Dünengold', { changesLook: true, detail: 'Weiche Dünen in der tiefen Sonne und Flächen aus mattem Gold.' }),
      item('look', 'Dune Gold', { changesLook: true, detail: 'Soft dunes in low sun and surfaces of matte gold.' }),
      item('look', 'Northern Lights', { changesLook: true, detail: 'Polar night with drifting bands of light above a quiet fjord.' }),
    ];
    const find = (query: string, uses = {}) => rank(looks, query, uses, 10);
    for (const query of ['img', 'dog', 'band', 'plan', 'not']) expect(find(query)).toEqual([]);
    expect(find('gold', { 'look:Dünengold': 9 }).map((h) => [h.item.name, h.weak])).toEqual([['Dune Gold', true], ['Dünengold', true]]);
  });
  it('trusts hidden text only where a word begins', () => {
    const [night] = rank(list, 'blau', {}, 10);
    expect([night?.item.name, night?.weak]).toEqual(['Nachtlicht einschalten', false]);
    expect(rank(list, 'filter', {}, 10).map((h) => h.weak)).toEqual([true]);
    expect(rank(list, 'nlf', {}, 10)).toEqual([]);
  });
  it('prefers what is used often', () => {
    expect(names('nacht', { 'look:Nachtschicht': 3 })[0]).toBe('Nachtschicht');
  });
});

describe('text snippets', () => {
  const snippets = [
    item('app', 'Portscan'),
    item('snippet', 'Portscan', { detail: 'nmap -sV {ziel}', keywords: ' baustein textbaustein snippet nmap -sV {ziel}' }),
    item('snippet', 'Vorlage', { keywords: 'ssti baustein textbaustein snippet {{7*7}} enumerate' }),
  ];
  const find = (query: string) => rank(snippets, query, {}, 10).map((h) => [h.item.id, !!h.weak]);
  it('come after a program of the same name', () => {
    expect(find('portscan')).toEqual([['app:Portscan', false], ['snippet:Portscan', false]]);
  });
  it('are found by their text, and make room for files when it is only a part of a word', () => {
    expect(find('nmap')).toEqual([['snippet:Portscan', false]]);
    expect(find('ssti')).toEqual([['snippet:Vorlage', false]]);
    expect(find('umerate')).toEqual([['snippet:Vorlage', true]]);
  });
});

describe('suggest', () => {
  it('shows favourites first and never twice', () => {
    const hits = suggest(list, { 'page:Dock': 1, 'app:Visual Studio Code': 5, gone: 9 }, ['page:Dock', 'look:Nachtschicht'], 5);
    expect(hits.map((h) => h.item.name)).toEqual(['Visual Studio Code', 'Dock', 'Nachtschicht']);
  });
});

describe('distinct', () => {
  it('numbers later windows of the same program', () => {
    expect(distinct(['window:a', 'app:b', 'window:a', 'window:a'])).toEqual(['window:a', 'app:b', 'window:a#1', 'window:a#2']);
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
