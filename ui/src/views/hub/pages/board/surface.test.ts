import { describe, expect, it } from 'vitest';
import { BOARD_PAPERS, type BoardItem, type Palette } from '$lib/types';
import { around, boxOf, freeSpot, GAP, hits, isImage, masonry, overlap, pulled, scaled, tidied, toBoard, toScreen, viewOf, zoomAt, type Box } from './geometry';
import { INKS, lineColor, NOTE_TEXT, noteColor, paperStyle } from './ink';
import { cleanItems, MAX_POINTS, pack, unpack } from './items';
import { EVEN, extend, finish, strokePath } from './stroke';
import { layoutOf, wrap } from './text';
import { target } from './web';

const image = (id: string, box: Box): BoardItem => ({ id, type: 'image', ...box, file: `${id}.png`, source: '' });
const at = (x: number, y: number, w = 100, h = 100): Box => ({ x, y, w, h });
const anyOverlap = (boxes: Box[]) => boxes.some((a, i) => boxes.some((b, k) => k > i && overlap(a, b)));

describe('hits', () => {
  it('touches an outline only at its line, and a filled shape everywhere', () => {
    const rect: BoardItem = { id: 'r', type: 'rect', ...at(0, 0, 200, 200), color: 'ink', size: 4, filled: false };
    expect(hits(rect, { x: 100, y: 100 }, 6)).toBe(false);
    expect(hits(rect, { x: 3, y: 100 }, 6)).toBe(true);
    expect(hits({ ...rect, filled: true }, { x: 100, y: 100 }, 6)).toBe(true);
    const ellipse: BoardItem = { ...rect, type: 'ellipse' };
    expect(hits(ellipse, { x: 100, y: 1 }, 6)).toBe(true);
    // The corner of the box is outside of the ellipse.
    expect(hits({ ...ellipse, filled: true }, { x: 5, y: 5 }, 6)).toBe(false);
  });
  it('finds arrows that point up and left, and a single dot of the pen', () => {
    const arrow: BoardItem = { id: 'a', type: 'arrow', x: 100, y: 100, w: -100, h: -100, color: 'ink', size: 4, filled: false };
    expect(hits(arrow, { x: 50, y: 52 }, 6)).toBe(true);
    expect(hits(arrow, { x: 90, y: 20 }, 6)).toBe(false);
    expect(hits({ id: 's', type: 'stroke', x: 10, y: 10, points: [0, 0, EVEN], color: 'ink', size: 4 }, { x: 14, y: 10 }, 6)).toBe(true);
  });
});

describe('resizing', () => {
  it('keeps the opposite corner and the shape of a picture', () => {
    expect(pulled(at(0, 0, 200, 100), 'nw', -100, -50, true, 10)).toEqual({ x: -100, y: -50, w: 300, h: 150 });
    // A flat line follows the pointer without a jump.
    expect(pulled(at(0, 0, 400, 4), 'se', 40, 3, true, 10).w).toBeCloseTo(440, 0);
  });
  it('never turns inside out', () => {
    const box = pulled(at(0, 0, 200, 100), 'se', -900, -900, true, 10);
    expect(box).toMatchObject({ x: 0, y: 0, w: 10, h: 5 });
    expect(pulled(at(0, 0), 'w', 900, 0, false, 10)).toMatchObject({ x: 90, w: 10 });
  });
  it('carries every kind of item along with a group', () => {
    const text: BoardItem = { id: 't', type: 'text', x: 100, y: 0, w: 0, text: 'Hallo', color: 'ink', size: 20 };
    expect(scaled(text, at(0, 0), at(0, 0, 200, 200))).toMatchObject({ x: 200, w: 0, size: 40 });
    const flat = scaled(image('i', at(0, 0, 100, 0)), at(0, 0, 100, 0), at(0, 0, 200, 0));
    expect(flat).toMatchObject({ w: 200, h: 0 });
  });
});

describe('arranging', () => {
  const pictures = [at(0, 0, 300, 200), at(40, 10, 200, 300), at(500, 20, 400, 100), at(20, 400, 300, 300), at(410, 380, 120, 90)].map((box, i) => image(`p${i}`, box));

  it('builds columns without overlaps and keeps every ratio', () => {
    const result = masonry(pictures.filter(isImage), { x: 10, y: 20 }, 1.6);
    expect(anyOverlap(result)).toBe(false);
    expect(around(result)).toMatchObject({ x: 10, y: 20 });
    result.forEach((p, i) => expect(p.w / p.h).toBeCloseTo((pictures[i] as Box).w / (pictures[i] as Box).h));
  });
  it('takes drawings on a picture along and covers nothing else', () => {
    const ring: BoardItem = { id: 'ring', type: 'ellipse', ...at(520, 40, 100, 50), color: 'red', size: 4, filled: false };
    const note: BoardItem = { id: 'note', type: 'sticky', x: 330, y: 160, w: 150, text: 'Hier bin ich', color: 'yellow', size: 20 };
    const all = [...pictures, ring, note];
    const result = tidied(all, new Set(pictures.map((p) => p.id)), 1.6);
    expect(result.map((item) => item.id)).toEqual(all.map((item) => item.id));
    const find = (id: string) => boxOf(result.find((item) => item.id === id)!);
    expect(find('note')).toEqual(boxOf(note));
    expect(result.filter(isImage).some((p) => overlap(p, find('note')))).toBe(false);
    const below = find('p2');
    const moved = find('ring');
    expect(moved.x > below.x && moved.x + moved.w < below.x + below.w && moved.y > below.y).toBe(true);
  });
  it('finds a free spot next to what is there', () => {
    const taken = [at(-200, -200, 400, 400)];
    const spot = freeSpot(taken, { w: 100, h: 100 }, { x: 0, y: 0 });
    expect(overlap({ ...spot, w: 100, h: 100 }, taken[0]!)).toBe(false);
    expect(Math.hypot(spot.x, spot.y)).toBeLessThan(600);
    const everywhere = [at(-1e5, -1e5, 2e5, 2e5)];
    expect(freeSpot(everywhere, { w: 100, h: 100 }, { x: 0, y: 0 }).x).toBe(1e5 + GAP);
    expect(freeSpot([], { w: 100, h: 50 }, { x: 0, y: 0 })).toMatchObject({ x: -50, y: -25 });
  });
});

describe('view', () => {
  const size = { w: 1000, h: 600 };
  it('keeps the point under the pointer while zooming, up to the limits', () => {
    const pointer = { x: 120, y: 480 };
    let view = { x: 40, y: -30, zoom: 1 };
    const under = toBoard(view, size, pointer);
    for (const factor of [1.3, 1.3, 0.2, 100, 1e-9]) {
      view = zoomAt(view, size, pointer, factor);
      const now = toScreen(view, size, under);
      expect(now.x).toBeCloseTo(pointer.x, 4);
      expect(now.y).toBeCloseTo(pointer.y, 4);
    }
    expect(view.zoom).toBe(0.05);
  });
  it('shows everything without blowing up small things', () => {
    expect(viewOf(at(0, 0, 100, 100), size)).toEqual({ x: 50, y: 50, zoom: 1 });
    const far = viewOf(at(0, 0, 4000, 100), size, 0);
    expect(far.zoom).toBe(0.25);
  });
});

describe('text', () => {
  const measure = (s: string) => s.length * 10;
  it('breaks at spaces, inside long words, and keeps empty lines', () => {
    expect(wrap('ein kurzer Satz', 100, measure)).toEqual(['ein kurzer', 'Satz']);
    expect(wrap('Donaudampfschiff', 60, measure)).toEqual(['Donaud', 'ampfsc', 'hiff']);
    expect(wrap('a\r\n\r\nb', 100, measure)).toEqual(['a', '', 'b']);
    expect(wrap('ein kurzer Satz', 0, measure)).toEqual(['ein kurzer Satz']);
    expect(wrap('', 50, measure)).toEqual(['']);
  });
  it('never loses a letter', () => {
    const text = 'Farben: Terrakotta an der langen Wand, Fensterbankverlängerung bleibt weiß.';
    for (let width = 30; width < 400; width += 10) expect(wrap(text, width, measure).join('').replaceAll(' ', '')).toBe(text.replaceAll(' ', ''));
  });
  it('lets a note grow with its text', () => {
    const note = { id: 'n', type: 'sticky' as const, x: 0, y: 0, w: 200, text: '', color: 'yellow', size: 20 };
    expect(layoutOf(note).height).toBe(160);
    expect(layoutOf({ ...note, text: 'Zeile\n'.repeat(20) }).height).toBeGreaterThan(500);
  });
});

describe('pen', () => {
  it('leaves out points that are too close and ends where the pointer ends', () => {
    const points: number[] = [];
    extend(points, 0, 0, EVEN, 2);
    expect(extend(points, 1, 0, EVEN, 2)).toBe(false);
    expect(extend(points, 10, 0, EVEN, 2)).toBe(true);
    finish(points, 12, 3);
    expect(points.slice(-3)).toEqual([12, 3, EVEN]);
  });
  it('draws a dot, a line, and an area when the pressure changes', () => {
    expect(strokePath([5, 5, EVEN], 4)).toEqual({ d: 'M5 5h0', filled: false });
    expect(strokePath([0, 0, EVEN, 10, 0, EVEN, 20, 5, EVEN], 4).filled).toBe(false);
    const area = strokePath([0, 0, 0.2, 10, 0, 0.9, 10, 0, 0.9], 4);
    expect(area.filled).toBe(true);
    expect(area.d).not.toMatch(/NaN|Infinity/);
  });
});

describe('colours', () => {
  const light = (hex: string) => {
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)) as [number, number, number];
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contrast = (a: string, b: string) => (Math.max(light(a), light(b)) + 0.05) / (Math.min(light(a), light(b)) + 0.05);

  it('are readable on every paper', () => {
    for (const [scheme, surface, text] of [['light', '#fdf9ef', '#222222'], ['dark', '#1d2433', '#ffffff']] as const) {
      const palette = { scheme, bg: surface, surface, text } as Palette;
      for (const paper of BOARD_PAPERS) {
        const { background, tone } = paperStyle(paper, palette);
        for (const ink of INKS) expect(contrast(lineColor(ink, tone), background), `${ink} on ${paper}`).toBeGreaterThan(3);
      }
    }
    for (const ink of INKS) expect(contrast(NOTE_TEXT, noteColor(ink)), ink).toBeGreaterThan(7);
  });
});

describe('items from outside', () => {
  it('survive a trip over the clipboard', () => {
    const items: BoardItem[] = [image('a', at(1, 2)), { id: 'b', type: 'sticky', x: 0, y: 0, w: 200, text: 'Zettel', color: 'pink', size: 20 }];
    const { board, text } = pack(items);
    expect(unpack(board)).toEqual(items);
    expect(text).toBe('Zettel');
  });
  it('are left out when they cannot be drawn', () => {
    expect(unpack('')).toEqual([]);
    expect(unpack('{"type":"image"}')).toEqual([]);
    const good = image('a', at(0, 0));
    const items = cleanItems([
      null, 7, { type: 'video', x: 0, y: 0 }, { ...good, x: '1' }, { ...good, w: 0 }, { ...good, x: 1e300 }, { ...good, y: NaN },
      { type: 'stroke', x: 0, y: 0, points: [1, 2] }, { type: 'stroke', x: 0, y: 0, points: [1, 2, null] }, { type: 'stroke', x: 0, y: 0, points: Array(MAX_POINTS + 3).fill(0) },
      { type: 'text', x: 0, y: 0, text: '  ' }, good, good,
      { type: 'rect', x: 0, y: 0, w: 5, h: 5, color: 'url(evil)', size: -3 },
    ]);
    expect(items.map((item) => item.type)).toEqual(['image', 'image', 'rect']);
    expect(new Set(items.map((item) => item.id)).size).toBe(3);
    expect(items[2]).toMatchObject({ color: 'ink', size: 6, filled: false });
  });
});

describe('web addresses', () => {
  it('opens addresses and searches for everything else', () => {
    expect(target('https://example.org/a b')).toBe('https://example.org/a%20b');
    expect(target(' example.org ')).toBe('https://example.org/');
    expect(target('example.org/bild?x=1')).toBe('https://example.org/bild?x=1');
    for (const words of ['rotes Sofa', 'sofa', 'javascript:alert(1)', 'file:///C:/geheim.txt', 'https://', 'du@example.org']) {
      expect(target(words)).toMatch(/^https:\/\/www\.google\.com\/search\?udm=2&q=/);
    }
  });
});
