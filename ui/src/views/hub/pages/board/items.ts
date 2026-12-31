// Items from outside: files that were edited or damaged, and the clipboard.
import type { BoardItem } from '$lib/types';
import { INKS, type Ink } from './ink';

const FAR = 1e7;
const MAX_TEXT = 20_000;
/** Numbers of one pen stroke, three for each point. */
export const MAX_POINTS = 30_000;
/** The same limit as in the backend. */
export const MAX_ITEMS = 5000;

export const newId = (): string => crypto.randomUUID();

const finite = (n: unknown, limit = FAR): n is number => typeof n === 'number' && Math.abs(n) <= limit;
const positive = (n: unknown): n is number => finite(n) && n > 0;
const text = (s: unknown, max: number): string => (typeof s === 'string' ? s.slice(0, max) : '');

function cleaned(raw: unknown): BoardItem | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined;
  const { id, type, x, y, w, h, file, source, points, color, size, filled, text: words } = raw as Record<string, unknown>;
  if (!finite(x) || !finite(y)) return undefined;
  const place = { id: text(id, 64) || newId(), x, y };
  const ink = { color: INKS.includes(color as Ink) ? (color as Ink) : 'ink', size: positive(size) ? Math.min(size, 2000) : 6 };
  switch (type) {
    case 'image':
      return positive(w) && positive(h) && typeof file === 'string' ? { ...place, type, w, h, file, source: text(source, 4096) } : undefined;
    case 'stroke': {
      if (!Array.isArray(points) || points.length < 3 || points.length % 3 || points.length > MAX_POINTS || !points.every((n) => finite(n))) return undefined;
      return { ...place, type, points, ...ink };
    }
    case 'text':
      // Left over when the app ends while an empty text is open.
      if (!text(words, MAX_TEXT).trim()) return undefined;
      return { ...place, type, w: positive(w) ? w : 0, text: text(words, MAX_TEXT), ...ink };
    case 'sticky':
      return { ...place, type, w: positive(w) ? w : 200, text: text(words, MAX_TEXT), ...ink };
    case 'arrow':
      return finite(w) && finite(h) ? { ...place, type, w, h, ...ink, filled: false } : undefined;
    case 'rect':
    case 'ellipse':
      return positive(w) && positive(h) ? { ...place, type, w, h, ...ink, filled: filled === true } : undefined;
    default:
      return undefined;
  }
}

/** Leaves out what cannot be drawn, and makes sure that every id exists only once. */
export function cleanItems(raw: unknown): BoardItem[] {
  if (!Array.isArray(raw)) return [];
  const seen = new Set<string>();
  return raw.slice(0, MAX_ITEMS).flatMap((entry) => {
    const item = cleaned(entry);
    if (!item) return [];
    if (seen.has(item.id)) item.id = newId();
    seen.add(item.id);
    return [item];
  });
}

export const copies = (items: BoardItem[], dx: number, dy: number): BoardItem[] => items.map((item) => ({ ...item, id: newId(), x: item.x + dx, y: item.y + dy }));

/** Own format on the clipboard. Other programs get the texts. */
export const CLIP = 'application/x-noble-board';

export function pack(items: BoardItem[]): { board: string; text: string } {
  return { board: JSON.stringify(items), text: items.flatMap((item) => ('text' in item && item.text ? [item.text] : [])).join('\n\n') };
}

export function unpack(board: string): BoardItem[] {
  try {
    return cleanItems(JSON.parse(board));
  } catch {
    return [];
  }
}
