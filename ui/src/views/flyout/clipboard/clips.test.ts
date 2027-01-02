import { describe, expect, it } from 'vitest';
import type { ClipEntry } from '$lib/types';
import { asSnippet, excerpt, filterClips, preview, quickIndex, sourceName } from './clips';

const clip = (kind: ClipEntry['kind'], text: string): ClipEntry => ({ id: text, kind, text, image: '', width: 0, height: 0, sourceApp: '', pinned: false, createdAt: 0 });

describe('clipboard previews', () => {
  it('removes shared indentation and empty first lines', () => {
    expect(excerpt('\n\n    if (a) {\n      b();\n    }', 3)).toBe('if (a) {\n  b();\n}');
    expect(excerpt('x'.repeat(5000), 2)).toHaveLength(400);
    expect(excerpt('', 2)).toBe('');
  });
  it('splits links', () => {
    expect(preview(clip('link', 'https://www.example.com/a%20b?x=1'))).toEqual({ kind: 'link', host: 'example.com', rest: '/a b?x=1' });
    expect(preview(clip('link', 'https://example.com/'))).toMatchObject({ rest: '' });
    expect(preview(clip('link', 'https://example.com/%E0%A4%A'))).toMatchObject({ kind: 'text' });
    expect(preview(clip('link', 'not a link'))).toMatchObject({ kind: 'text' });
  });
  it('names files and counts the rest', () => {
    expect(preview(clip('files', 'C:\\Docs\\A.pdf\nC:\\Docs\\B.pdf'))).toEqual({ kind: 'files', first: 'A.pdf', folder: 'C:\\Docs', more: 1 });
  });
  it('filters by kind', () => {
    const list = [clip('text', 'a'), clip('code', 'b')];
    expect(filterClips(list, 'all')).toBe(list);
    expect(filterClips(list, 'code').map((c) => c.text)).toEqual(['b']);
  });
  it('keeps a text as a snippet in which nothing is replaced', () => {
    expect(asSnippet(clip('code', '\r\n  nmap {ziel}\r\nls\r'))).toEqual({ title: 'nmap {ziel}', text: '\n  nmap {ziel}\nls\n', keywords: '', fields: [] });
    expect(asSnippet(clip('text', 'x'.repeat(300)))?.title).toHaveLength(100);
    for (const other of [clip('image', 'x'), clip('files', 'x'), clip('text', ' \n'), clip('text', 'x'.repeat(20_001))]) expect(asSnippet(other)).toBeUndefined();
  });
  it('names the source', () => {
    expect(sourceName('chrome.exe')).toBe('Chrome');
    expect(sourceName('')).toBe('');
  });
});

describe('quickIndex', () => {
  const key = (code: string, extra = {}) => ({ key: '', code, ctrlKey: false, altKey: false, shiftKey: false, ...extra });
  it('uses plain digits only without a search', () => {
    expect(quickIndex(key('Digit1'), false)).toBe(0);
    expect(quickIndex(key('Numpad9'), false)).toBe(8);
    expect(quickIndex(key('Digit1'), true)).toBeNull();
    expect(quickIndex(key('Digit3', { ctrlKey: true }), true)).toBe(2);
  });
  it('ignores 0 and other keys', () => {
    expect(quickIndex(key('Digit0'), false)).toBeNull();
    expect(quickIndex(key('Digit7', { shiftKey: true }), false)).toBeNull();
    expect(quickIndex(key('KeyA'), false)).toBeNull();
  });
});
