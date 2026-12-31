import FileText from '@lucide/svelte/icons/file-text';
import File from '@lucide/svelte/icons/file';
import Folder from '@lucide/svelte/icons/folder';
import { describe, expect, it } from 'vitest';
import { extension, fileGlyph, nextTile, select, type Selection } from './files';

const order = ['a', 'b', 'c', 'd'];
const none: Selection = { ids: new Set(), anchor: null };
const click = (s: Selection, id: string, toggle = false, range = false) => select(order, s, id, { toggle, range });
const ids = (s: Selection) => [...s.ids].sort().join('');

describe('selection', () => {
  it('works like the Explorer', () => {
    const one = click(none, 'b');
    expect(ids(one)).toBe('b');
    expect(ids(click(one, 'd', false, true))).toBe('bcd');
    expect(ids(click(one, 'a', false, true))).toBe('ab');
    expect(ids(click(one, 'd', true))).toBe('bd');
    expect(ids(click(click(one, 'd', true), 'd', true))).toBe('b');
    expect(ids(click(click(one, 'd', true), 'c', false, true))).toBe('cd');
  });
  it('starts a range only from a known file', () => {
    expect(ids(click({ ids: new Set(['x']), anchor: 'x' }, 'c', false, true))).toBe('c');
  });
});

describe('files', () => {
  it('finds glyphs by extension', () => {
    expect(fileGlyph({ name: 'Bericht.PDF', isDir: false })).toBe(FileText);
    expect(fileGlyph({ name: 'v1.2', isDir: true })).toBe(Folder);
    expect(fileGlyph({ name: 'LICENSE', isDir: false })).toBe(File);
    expect(extension('archive.tar.gz')).toBe('gz');
    expect(extension('.')).toBe('');
  });
  it('moves through the grid', () => {
    expect(nextTile('ArrowDown', 1, 6, 4)).toBe(5);
    expect(nextTile('ArrowDown', 3, 6, 4)).toBe(3);
    expect(nextTile('ArrowLeft', 0, 6, 4)).toBe(0);
    expect(nextTile('Enter', 0, 6, 4)).toBeNull();
  });
});
