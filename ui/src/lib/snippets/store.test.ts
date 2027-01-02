import { beforeEach, expect, it, vi } from 'vitest';
import type { StoredSnippet } from '$lib/types';
import { searchSnippets } from './search';
import { decoded, firstLine, oneLine, snippets, type TextSnippet } from './store';

const saved = vi.hoisted(() => [] as Partial<StoredSnippet>[]);
vi.mock('$lib/ipc', () => ({
  items: () => ({ list: async () => saved, save: async (item: Partial<StoredSnippet>) => void saved.push(item), remove: async () => {}, onChange: () => () => {} }),
}));
beforeEach(() => void (saved.length = 0));

const PAYLOADS = ['{"a":"{{7*7}}"}', '${HOME} {% x %}', 'C:\\x\\{ziel}', '%00%0d%0a', '\ufeffBOM', 'Grüße 🦊\n\ttab\n', '<?php system($_GET[0]); ?>', '\u001b[201~\u0001'];

it('reads back every text exactly, and stores none of them as it is', async () => {
  for (const text of PAYLOADS) {
    saved.length = 0;
    await snippets.save({ title: 'x', text });
    expect(JSON.stringify(saved)).not.toContain(JSON.stringify(text).slice(1, -1));
    expect((await snippets.list())[0]!.text).toBe(text);
  }
});

it('sends only what has changed', async () => {
  await snippets.save({ id: 'a', title: 'x' });
  expect(saved).toEqual([{ id: 'a', title: 'x' }]);
});

it('sorts by title and leaves out what it cannot read', () => {
  const entry = (title: string, text64: unknown) => ({ id: title, title, text64, keywords: '', fields: [], createdAt: 0, updatedAt: 0 }) as StoredSnippet;
  const list = [entry('b', 'eA=='), entry('ä', 'eA=='), entry('broken', '%'), entry('half', '/w=='), entry('empty', ''), entry('none', undefined)];
  expect(decoded(list).map((s) => s.title)).toEqual(['ä', 'b']);
});

it('finds the first line with something in it', () => {
  expect(firstLine('\n  \r\n\t nmap -sV  \r\nmore')).toBe('nmap -sV');
  expect(firstLine(' \n ')).toBe('');
  expect(firstLine('🦊'.repeat(300))).toBe('🦊'.repeat(100));
});

it('shows the beginning in one line', () => {
  expect(oneLine('\n{\n\t"a": 1\n}\n')).toBe('{ "a": 1 }');
  expect(oneLine(' \n ')).toBe('');
});

it('searches the title first, then keywords and text', () => {
  const entry = (title: string, text: string, keywords = ''): TextSnippet => ({ id: title, title, text, keywords, fields: [], createdAt: 0, updatedAt: 0 });
  const list = [entry('Begrüßung', 'Hallo Portscan'), entry('Portscan', 'nmap -sV {ziel}', 'dienste'), entry('Vorlage', '{{7*7}}')];
  const find = (query: string) => searchSnippets(list, query).map((s) => s.title);
  expect(find(' ')).toEqual(['Begrüßung', 'Portscan', 'Vorlage']);
  expect(find('portscan')).toEqual(['Portscan', 'Begrüßung']);
  expect(find('begrussung')).toEqual([]);
  expect(find('begruß')).toEqual(['Begrüßung']);
  expect(find('dienste NMAP')).toEqual(['Portscan']);
  expect(find('{{7')).toEqual(['Vorlage']);
  expect(find('nichts')).toEqual([]);
});
