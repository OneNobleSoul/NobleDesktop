import { describe, expect, it } from 'vitest';
import type { Note } from '$lib/types';
import { excerpt, findNotes, noteTitle, prefix, wrap } from './list';

const note = (id: string, over: Partial<Note>): Note => ({ id, title: '', body: '', color: '', pinned: false, createdAt: 0, updatedAt: 0, day: '', stage: 'none', cover: '', ...over });

describe('list', () => {
  it('takes title and excerpt from the text', () => {
    expect(noteTitle({ title: '', body: '\n# Ideen\n- eins' })).toBe('Ideen');
    expect(excerpt({ title: '', body: '# Ideen\n\n- **eins**' })).toBe('eins');
    expect(excerpt({ title: 'Ideen', body: '# Ideen\nzwei' })).toBe('zwei');
    expect(excerpt({ title: 'x', body: '' })).toBe('');
  });
  it('searches without accents and sorts pinned notes first', () => {
    const all = [note('a', { body: 'Käse kaufen', updatedAt: 1 }), note('b', { title: 'Kaufhaus', updatedAt: 2 }), note('c', { body: 'kaufen', pinned: true })];
    expect(findNotes(all, '').map((n) => n.id)).toEqual(['c', 'b', 'a']);
    expect(findNotes(all, 'kase').map((n) => n.id)).toEqual(['a']);
    expect(findNotes(all, 'kauf').map((n) => n.id)).toEqual(['c', 'b', 'a']);
  });
});

describe('marks', () => {
  it('wraps and unwraps', () => {
    const bold = wrap('ein Wort hier', { start: 4, end: 8 }, '**');
    expect(bold).toEqual({ text: 'ein **Wort** hier', selection: { start: 6, end: 10 } });
    expect(wrap(bold.text, bold.selection, '**')).toEqual({ text: 'ein Wort hier', selection: { start: 4, end: 8 } });
  });
  it('marks whole lines', () => {
    const list = prefix('eins\nzwei\ndrei', { start: 2, end: 7 }, '- ');
    expect(list.text).toBe('- eins\n- zwei\ndrei');
    expect(prefix(list.text, list.selection, '- ').text).toBe('eins\nzwei\ndrei');
  });
});
