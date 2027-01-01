// Outlines of drawn things, and the board as one picture for the export and the list.
import type { BoardItem } from '$lib/types';
import { around, boxOf, center, grow, isImage, type Box, type ImageItem, type ShapeItem, type Size } from './geometry';
import { FILL, gridStep, lineColor, noteColor, NOTE_TEXT, type PaperStyle, type Tone } from './ink';
import { strokePath, type StrokePath } from './stroke';
import { fontOf, layoutOf, LINE, type TextItem } from './text';

type DrawnItem = Exclude<BoardItem, { type: 'image' | 'text' | 'sticky' }>;

export const isDrawn = (item: BoardItem): item is DrawnItem => item.type === 'stroke' || item.type === 'rect' || item.type === 'ellipse' || item.type === 'arrow';

const NOTE_RADIUS = 0.03;
export const noteRadius = (item: TextItem): number => item.w * NOTE_RADIUS;

const n = (value: number) => String(Math.round(value * 100) / 100);

function shapePath({ type, w, h, size }: ShapeItem): string {
  if (type === 'rect') {
    const r = Math.min(size * 1.2 + 4, w / 2, h / 2);
    const corner = (dx: number, dy: number) => `a${n(r)} ${n(r)} 0 0 1 ${n(dx * r)} ${n(dy * r)}`;
    return `M${n(r)} 0H${n(w - r)}${corner(1, 1)}V${n(h - r)}${corner(-1, 1)}H${n(r)}${corner(-1, -1)}V${n(r)}${corner(1, -1)}Z`;
  }
  if (type === 'ellipse') return `M0 ${n(h / 2)}a${n(w / 2)} ${n(h / 2)} 0 1 1 ${n(w)} 0a${n(w / 2)} ${n(h / 2)} 0 1 1 ${n(-w)} 0Z`;
  const angle = Math.atan2(h, w);
  const head = Math.min(size * 3 + 8, Math.hypot(w, h) * 0.6);
  const wing = (turn: number) => `${n(w - Math.cos(angle + turn) * head)} ${n(h - Math.sin(angle + turn) * head)}`;
  return `M0 0L${n(w)} ${n(h)}M${wing(0.5)}L${n(w)} ${n(h)}L${wing(-0.5)}`;
}

const paths = new WeakMap<DrawnItem, StrokePath>();

/** Outline relative to the position of the item. */
export function pathOf(item: DrawnItem): StrokePath {
  let path = paths.get(item);
  if (!path) {
    path = item.type === 'stroke' ? strokePath(item.points, item.size) : { d: shapePath(item), filled: false };
    paths.set(item, path);
  }
  return path;
}

// Picture of the board ----------------------------------------------------------

type Context = CanvasRenderingContext2D;

function drawText(ctx: Context, item: TextItem, tone: Tone, scale: number): void {
  const { lines, padding, width, height } = layoutOf(item);
  if (item.type === 'sticky') {
    ctx.save();
    ctx.shadowColor = 'rgb(0 0 0 / 0.22)';
    // Shadows ignore the scale of the canvas.
    ctx.shadowBlur = 14 * scale;
    ctx.shadowOffsetY = 4 * scale;
    ctx.fillStyle = noteColor(item.color);
    ctx.beginPath();
    ctx.roundRect(0, 0, width, height, noteRadius(item));
    ctx.fill();
    ctx.restore();
  }
  ctx.fillStyle = item.type === 'sticky' ? NOTE_TEXT : lineColor(item.color, tone);
  ctx.font = fontOf(item.size);
  const { fontBoundingBoxAscent: up, fontBoundingBoxDescent: down } = ctx.measureText('x');
  const line = item.size * LINE;
  lines.forEach((text, i) => ctx.fillText(text, padding, padding + i * line + (line - up - down) / 2 + up));
}

function drawItem(ctx: Context, item: BoardItem, tone: Tone, scale: number, image: CanvasImageSource | undefined): void {
  ctx.save();
  ctx.translate(item.x, item.y);
  if (isImage(item)) {
    if (image) {
      ctx.drawImage(image, 0, 0, item.w, item.h);
    } else {
      ctx.fillStyle = tone === 'dark' ? 'rgb(255 255 255 / 0.18)' : 'rgb(0 0 0 / 0.14)';
      ctx.fillRect(0, 0, item.w, item.h);
    }
  } else if (isDrawn(item)) {
    const { d, filled } = pathOf(item);
    const path = new Path2D(d);
    const color = lineColor(item.color, tone);
    ctx.fillStyle = ctx.strokeStyle = color;
    if ('filled' in item && item.filled) {
      ctx.globalAlpha = FILL;
      ctx.fill(path);
      ctx.globalAlpha = 1;
    }
    if (filled) ctx.fill(path);
    else {
      ctx.lineWidth = item.size;
      ctx.lineCap = ctx.lineJoin = 'round';
      ctx.stroke(path);
    }
  } else {
    drawText(ctx, item, tone, scale);
  }
  ctx.restore();
}

function drawPaper(ctx: Context, area: Box, scale: number, { background, pattern }: PaperStyle): void {
  ctx.fillStyle = background;
  ctx.fillRect(area.x - 1, area.y - 1, area.w + 2, area.h + 2);
  if (!pattern) return;
  const { kind, color } = pattern;
  const step = gridStep(scale);
  ctx.fillStyle = color;
  const first = (from: number) => Math.ceil(from / step) * step;
  const width = 1 / scale;
  if (kind === 'dots') {
    ctx.globalAlpha = 0.22;
    for (let x = first(area.x); x < area.x + area.w; x += step) for (let y = first(area.y); y < area.y + area.h; y += step) ctx.fillRect(x - width, y - width, 2 * width, 2 * width);
  } else {
    const strong = (at: number) => (Math.round(at / step) % 5 ? 0.09 : 0.2);
    for (let x = first(area.x); x < area.x + area.w; x += step) {
      ctx.globalAlpha = strong(x);
      ctx.fillRect(x, area.y, width, area.h);
    }
    for (let y = first(area.y); y < area.y + area.h; y += step) {
      ctx.globalAlpha = strong(y);
      ctx.fillRect(area.x, y, area.w, width);
    }
  }
  ctx.globalAlpha = 1;
}

/** Canvas of the given size with an area of the board in the middle. */
function prepare(area: Box, width: number, height: number): { ctx: Context; scale: number } {
  const canvas = document.createElement('canvas');
  [canvas.width, canvas.height] = [width, height];
  const ctx = canvas.getContext('2d');
  if (!ctx) throw new Error('2D canvas unavailable');
  ctx.imageSmoothingQuality = 'high';
  const scale = Math.min(width / area.w, height / area.h);
  ctx.setTransform(scale, 0, 0, scale, width / 2 - (area.x + area.w / 2) * scale, height / 2 - (area.y + area.h / 2) * scale);
  return { ctx, scale };
}

const MARGIN = 48;
const MAX_SIDE = 12_000;
const MAX_PIXELS = 32_000_000;

/** Size of the export: twice the size of the board, or as large as a canvas can reasonably be. */
function exportSize(area: Size): Size {
  const scale = Math.min(2, MAX_SIDE / Math.max(area.w, area.h), Math.sqrt(MAX_PIXELS / (area.w * area.h)));
  return { w: Math.max(1, Math.round(area.w * scale)), h: Math.max(1, Math.round(area.h * scale)) };
}

/** Everything on the board as PNG in a data URL. Pictures are loaded one after another to save memory. */
export async function exportPng(items: BoardItem[], paper: PaperStyle, load: (file: string) => Promise<CanvasImageSource | undefined>): Promise<string> {
  const content = around(items.map(boxOf));
  if (!content) throw new Error('the board is empty');
  const area = grow(content, MARGIN);
  const size = exportSize(area);
  const { ctx, scale } = prepare(area, size.w, size.h);
  drawPaper(ctx, area, scale, paper);
  for (const item of items) drawItem(ctx, item, paper.tone, scale, isImage(item) ? await load(item.file) : undefined);
  return ctx.canvas.toDataURL('image/png');
}

const PREVIEW: Size = { w: 480, h: 300 };
/** Smaller pictures only appear as an area. Hardly anybody could tell the difference at this size. */
const PREVIEW_PICTURES = 48;

/** Small picture for the list. Undefined as long as `shown` answers that a photo it needs is still loading. */
export function drawPreview(items: BoardItem[], paper: PaperStyle, shown: (item: ImageItem) => CanvasImageSource | 'loading' | undefined): string | undefined {
  const content = around(items.map(boxOf));
  if (!content) return '';
  const large = items.filter(isImage).sort((a, b) => b.w * b.h - a.w * a.h).slice(0, PREVIEW_PICTURES);
  const photos = new Map<string, CanvasImageSource | undefined>();
  for (const item of large) {
    const photo = shown(item);
    if (photo === 'loading') return undefined;
    photos.set(item.id, photo);
  }
  const free = Math.max(content.w / PREVIEW.w, content.h / PREVIEW.h) * 24;
  // A single note should not look like a poster.
  const [w, h] = [Math.max(content.w + 2 * free, 640), Math.max(content.h + 2 * free, 400)];
  const middle = center(content);
  const { ctx, scale } = prepare({ x: middle.x - w / 2, y: middle.y - h / 2, w, h }, PREVIEW.w, PREVIEW.h);
  const visible = { x: middle.x - PREVIEW.w / scale / 2, y: middle.y - PREVIEW.h / scale / 2, w: PREVIEW.w / scale, h: PREVIEW.h / scale };
  drawPaper(ctx, visible, scale, paper);
  for (const item of items) drawItem(ctx, item, paper.tone, scale, photos.get(item.id));
  return ctx.canvas.toDataURL('image/webp', 0.8);
}
