// A small Markdown reader. It produces plain data, never HTML, and Markdown.svelte renders
// that data as text nodes. So nothing a note contains can become markup or script.

export type Inline =
  | { type: 'text' | 'code'; text: string }
  | { type: 'strong' | 'em' | 'del'; children: Inline[] }
  | { type: 'link'; href: string; children: Inline[] };

/** `checked` is null for ordinary items. `line` points into the source, to tick a box there. */
export interface ListItem { content: Inline[]; depth: number; marker: string; checked: boolean | null; line: number }
export type Block =
  | { type: 'heading'; level: 1 | 2 | 3; content: Inline[] }
  | { type: 'paragraph' | 'quote'; lines: Inline[][] }
  | { type: 'list'; items: ListItem[] }
  | { type: 'code'; text: string }
  | { type: 'rule' };

const MAX_NESTING = 6;

/** Only addresses that open in a browser or mail program. */
export function safeHref(href: string): string | null {
  const url = URL.canParse(href) ? new URL(href) : null;
  return url && ['http:', 'https:', 'mailto:'].includes(url.protocol) ? url.href : null;
}

const MARKS: [mark: string, type: 'strong' | 'em' | 'del'][] = [['**', 'strong'], ['__', 'strong'], ['~~', 'del'], ['*', 'em'], ['_', 'em']];
const isWord = (c: string | undefined): boolean => c !== undefined && /[\p{L}\p{N}]/u.test(c);

export function parseInline(source: string, nesting = 0): Inline[] {
  const out: Inline[] = [];
  let plain = '';
  /** Marks without an end in the rest of the text. Searching again each time would get slow. */
  const open = new Set<string>();
  const flush = () => {
    if (plain) out.push({ type: 'text', text: plain });
    plain = '';
  };
  const add = (node: Inline) => {
    flush();
    out.push(node);
  };

  let i = 0;
  while (i < source.length) {
    const c = source[i]!;
    if (c === '\\' && /[\\`*_~[\]()#>.!-]/.test(source[i + 1] ?? '')) {
      plain += source[i + 1];
      i += 2;
      continue;
    }
    if (c === '`' && !open.has(c)) {
      const end = source.indexOf('`', i + 1);
      if (end < 0) open.add(c);
      if (end > i + 1) {
        add({ type: 'code', text: source.slice(i + 1, end) });
        i = end + 1;
        continue;
      }
    }
    if (c === '[' && nesting < MAX_NESTING && !open.has(c)) {
      if (!source.includes('](', i)) open.add(c);
      const m = /^\[([^\]]{1,500})\]\(([^()\s]{1,2000})\)/.exec(source.slice(i, i + 2600));
      const href = m && safeHref(m[2]!);
      if (m && href) {
        add({ type: 'link', href, children: parseInline(m[1]!, MAX_NESTING) });
        i += m[0].length;
        continue;
      }
    }
    if (c === 'h' && !isWord(source[i - 1])) {
      const m = /^https?:\/\/[^\s<>]{1,2000}/.exec(source.slice(i, i + 2020));
      const raw = m?.[0].replace(/[.,;:!?)\]'"]+$/, '');
      const href = raw && safeHref(raw);
      if (raw && href) {
        add({ type: 'link', href, children: [{ type: 'text', text: raw }] });
        i += raw.length;
        continue;
      }
    }
    const mark = nesting < MAX_NESTING ? MARKS.find(([m]) => source.startsWith(m, i)) : undefined;
    // An underscore inside of a word is part of the word, as in snake_case.
    if (mark && !open.has(mark[0]) && !(c === '_' && isWord(source[i - 1])) && !/\s/.test(source[i + mark[0].length] ?? ' ')) {
      const from = i + mark[0].length;
      let end = source.indexOf(mark[0], from);
      while (end > 0 && (/\s/.test(source[end - 1]!) || (c === '_' && isWord(source[end + mark[0].length])))) end = source.indexOf(mark[0], end + 1);
      if (end < 0) open.add(mark[0]);
      if (end > from) {
        add({ type: mark[1], children: parseInline(source.slice(from, end), nesting + 1) });
        i = end + mark[0].length;
        continue;
      }
    }
    plain += c;
    i++;
  }
  flush();
  return out;
}

const ITEM = /^(\s*)([-*+]|\d{1,4}[.)])\s+(?:\[([ xX])\]\s+)?(.*)$/;

export function parseMarkdown(source: string): Block[] {
  const lines = source.replaceAll('\r\n', '\n').split('\n');
  const blocks: Block[] = [];
  let i = 0;
  const open = <T extends Block['type']>(type: T): Extract<Block, { type: T }> | null => {
    const last = blocks.at(-1);
    return last?.type === type && lines[i - 1]?.trim() ? (last as Extract<Block, { type: T }>) : null;
  };

  for (; i < lines.length; i++) {
    const line = lines[i]!;
    const trimmed = line.trim();
    if (!trimmed) continue;
    if (trimmed.startsWith('```')) {
      const end = lines.findIndex((l, n) => n > i && l.trim().startsWith('```'));
      const stop = end < 0 ? lines.length : end;
      blocks.push({ type: 'code', text: lines.slice(i + 1, stop).join('\n') });
      i = stop;
      continue;
    }
    const heading = /^(#{1,6})\s+(.+?)\s*#*$/.exec(trimmed);
    if (heading) {
      blocks.push({ type: 'heading', level: Math.min(3, heading[1]!.length) as 1 | 2 | 3, content: parseInline(heading[2]!) });
      continue;
    }
    if (/^(?:-{3,}|\*{3,}|_{3,})$/.test(trimmed)) {
      blocks.push({ type: 'rule' });
      continue;
    }
    const item = ITEM.exec(line);
    if (item) {
      const [, indent = '', mark = '', box, content = ''] = item;
      const entry: ListItem = {
        content: parseInline(content), depth: Math.min(4, Math.floor(indent.replaceAll('\t', '  ').length / 2)),
        marker: /\d/.test(mark) ? mark.replace(')', '.') : '', checked: box === undefined ? null : box !== ' ', line: i,
      };
      const last = blocks.at(-1);
      if (last?.type === 'list') last.items.push(entry);
      else blocks.push({ type: 'list', items: [entry] });
      continue;
    }
    const quote = trimmed.startsWith('>');
    const type = quote ? 'quote' : 'paragraph';
    const content = parseInline(quote ? trimmed.replace(/^>\s?/, '') : trimmed);
    const previous = open(type);
    if (previous) previous.lines.push(content);
    else blocks.push({ type, lines: [content] });
  }
  return blocks;
}

/** Flips the checkbox in one line of the source. */
export function toggleBox(source: string, line: number): string {
  const lines = source.split('\n');
  const old = lines[line];
  if (old === undefined) return source;
  lines[line] = old.replace(/\[([ xX])\]/, (_, mark: string) => (mark === ' ' ? '[x]' : '[ ]'));
  return lines.join('\n');
}

/** First line without marks, for notes that have no title. */
export const firstLine = (source: string): string =>
  (source.split('\n').find((l) => l.trim()) ?? '').replace(/^[\s#>*+-]+(?:\[[ xX]\])?\s*/, '').replace(/[*_`~]/g, '').trim();
