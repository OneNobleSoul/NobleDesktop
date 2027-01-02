// Draws marks on a canvas. The same code paints the editor, the preview while drawing and the exported file.
import { BLACK, channels, mixRgb, toRgb, WHITE } from '$lib/glass/color';
import { readableOn } from '$lib/theme';
import { arrowHead, type Area, type Mark } from './marks';
import { tiles } from './mosaic';

export type Context = CanvasRenderingContext2D;

export const TEXT_FONT = "'Segoe UI', 'Hanken Grotesk Variable', sans-serif";
export const TEXT_WEIGHT = 600;
export const LINE = 1.3;
/** Around letters, in the opposite brightness, so they can be read on every ground. */
export const outline = (size: number): number => size / 5;
export const outlineColor = readableOn;

/** What a highlighter leaves on white paper, or on a dark screen. */
export const inkOf = (color: string, dark: boolean): string => `rgb(${channels(dark ? mixRgb(toRgb(color), BLACK, 0.55) : mixRgb(toRgb(color), WHITE, 0.45))})`;

export function paint(ctx: Context, mark: Mark): void {
  ctx.save();
  // A black area is only safe when nothing of this can make it see-through or soft.
  ctx.globalAlpha = 1;
  ctx.globalCompositeOperation = 'source-over';
  ctx.shadowColor = 'transparent';
  ctx.filter = 'none';
  ctx.lineCap = ctx.lineJoin = 'round';
  switch (mark.kind) {
    case 'black':
      fill(ctx, mark.area, '#000000');
      break;
    case 'mosaic':
      for (const tile of tiles(mark.area, mark.tile, mark.colors, mark.seed)) fill(ctx, tile, tile.color);
      break;
    case 'highlight':
      ctx.globalCompositeOperation = mark.dark ? 'screen' : 'multiply';
      fill(ctx, mark.area, inkOf(mark.color, mark.dark));
      break;
    case 'box': {
      const { x, y, w, h } = mark.area;
      // A line of three pixels has its middle inside of one.
      const half = (mark.width % 2) / 2;
      ctx.strokeStyle = mark.color;
      ctx.lineWidth = mark.width;
      ctx.strokeRect(x + half, y + half, w - 2 * half, h - 2 * half);
      break;
    }
    case 'line':
    case 'arrow': {
      const { left, right, neck } = arrowHead(mark.from, mark.to, mark.width);
      const end = mark.kind === 'arrow' ? neck : mark.to;
      ctx.strokeStyle = ctx.fillStyle = mark.color;
      ctx.lineWidth = mark.width;
      ctx.beginPath();
      ctx.moveTo(mark.from.x, mark.from.y);
      ctx.lineTo(end.x, end.y);
      ctx.stroke();
      if (mark.kind === 'line') break;
      ctx.lineWidth = mark.width / 2;
      ctx.beginPath();
      ctx.moveTo(mark.to.x, mark.to.y);
      ctx.lineTo(left.x, left.y);
      ctx.lineTo(neck.x, neck.y);
      ctx.lineTo(right.x, right.y);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
      break;
    }
    case 'text': {
      const { at, size } = mark;
      ctx.font = `${TEXT_WEIGHT} ${size}px ${TEXT_FONT}`;
      const { fontBoundingBoxAscent: up, fontBoundingBoxDescent: down } = ctx.measureText('x');
      const line = size * LINE;
      ctx.strokeStyle = outlineColor(mark.color);
      ctx.lineWidth = outline(size);
      ctx.fillStyle = mark.color;
      const rows = mark.text.split('\n').map((text, i) => [text, at.y + i * line + (line - up - down) / 2 + up] as const);
      // All outlines first, or one would cover the letters of the row above.
      for (const [text, y] of rows) ctx.strokeText(text, at.x, y);
      for (const [text, y] of rows) ctx.fillText(text, at.x, y);
      break;
    }
  }
  ctx.restore();
}

function fill(ctx: Context, { x, y, w, h }: Area, color: string): void {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

/** This part of the picture and everything on it, in the order it was drawn: an arrow on a black area stays. */
export function paintAll(ctx: Context, picture: CanvasImageSource, { x, y, w, h }: Area, marks: readonly Mark[]): void {
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(picture, x, y, w, h, x, y, w, h);
  for (const mark of marks) paint(ctx, mark);
}
