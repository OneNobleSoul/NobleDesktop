import { describe, expect, it } from 'vitest';
import { firstLine, parseInline, parseMarkdown, safeHref, toggleBox, type Inline } from './markdown';

const flat = (nodes: Inline[]): string => nodes.map((n) => ('text' in n ? (n.type === 'code' ? `<code:${n.text}>` : n.text) : `<${n.type}:${flat(n.children)}>`)).join('');

describe('parseInline', () => {
  it.each([
    ['a **b** c', 'a <strong:b> c'],
    ['*a* and _b_ and ~~c~~', '<em:a> and <em:b> and <del:c>'],
    ['**a *b* c**', '<strong:a <em:b> c>'],
    ['`**raw**`', '<code:**raw**>'],
    ['snake_case_name', 'snake_case_name'],
    ['2 * 3 * 4', '2 * 3 * 4'],
    ['open **mark', 'open **mark'],
    ['\\*not\\*', '*not*'],
    ['[site](https://a.de/x)', '<link:site>'],
    ['see https://a.de/x?y=1.', 'see <link:https://a.de/x?y=1>.'],
  ])('%s', (source, expected) => expect(flat(parseInline(source))).toBe(expected));

  it('keeps markup and dangerous links as text', () => {
    expect(parseInline('<img src=x onerror=alert(1)>')).toEqual([{ type: 'text', text: '<img src=x onerror=alert(1)>' }]);
    for (const href of ['javascript:alert(1)', 'data:text/html,x', 'file:///c:/x', 'vbscript:x', '//evil', 'JaVaScRiPt:alert(1)']) {
      expect(safeHref(href), href).toBeNull();
      expect(flat(parseInline(`[x](${href})`))).toContain('[x]');
    }
    expect(safeHref('https://a.de')).toBe('https://a.de/');
  });
});

describe('parseMarkdown', () => {
  it('recognises blocks', () => {
    const blocks = parseMarkdown('# Title\n\nfirst\nsecond\n\n> quote\n\n- a\n  - b\n1. c\n\n```\n# code\n```\n---');
    expect(blocks.map((b) => b.type)).toEqual(['heading', 'paragraph', 'quote', 'list', 'code', 'rule']);
    expect(blocks[1]).toMatchObject({ lines: [[{ text: 'first' }], [{ text: 'second' }]] });
    expect(blocks[3]).toMatchObject({ items: [{ depth: 0, marker: '' }, { depth: 1 }, { marker: '1.' }] });
    expect(blocks[4]).toMatchObject({ text: '# code' });
  });
  it('separates paragraphs by empty lines', () => {
    expect(parseMarkdown('a\n\nb')).toHaveLength(2);
  });
  it('knows checkboxes and toggles them in the source', () => {
    const source = 'x\n- [ ] milk\n- [x] bread';
    const list = parseMarkdown(source).find((b) => b.type === 'list')!;
    expect(list.items.map((i) => [i.checked, i.line])).toEqual([[false, 1], [true, 2]]);
    expect(toggleBox(source, 1)).toBe('x\n- [x] milk\n- [x] bread');
    expect(toggleBox(source, 2)).toBe('x\n- [ ] milk\n- [ ] bread');
    expect(toggleBox(source, 9)).toBe(source);
  });
  it('survives an open code fence and long input', () => {
    expect(parseMarkdown('```\nabc')).toEqual([{ type: 'code', text: 'abc' }]);
    const start = performance.now();
    parseMarkdown('*a _b '.repeat(3000));
    parseMarkdown('['.repeat(10_000));
    expect(performance.now() - start).toBeLessThan(1500);
  });
});

it('finds a title', () => {
  expect(firstLine('\n## **Ideas** for `later`\nmore')).toBe('Ideas for later');
  expect(firstLine('- [ ] milk')).toBe('milk');
  expect(firstLine('')).toBe('');
});
