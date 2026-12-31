// Geometry of the widget layer. Widgets are stored as a fraction of the work area plus a size
// in CSS pixels, both for a 1920 x 1000 screen. Smaller screens show them proportionally smaller.
import type { MonitorInfo, Rect, WidgetInstance } from '$lib/types';
import { widgetDef } from '$lib/widgets/registry';

export interface Size { w: number; h: number }

export const GRID = 8;
/** Smallest distance to the edge of the screen. */
export const MARGIN = 8;
const REFERENCE: Size = { w: 1920, h: 1000 };
const MIN_SCALE = 0.5;
/** The content of widgets is made for sizes down to this one. Below it, the content is shrunk as a whole. */
const MIN_CONTENT = 0.65;

const clamp = (n: number, min: number, max: number): number => Math.max(min, Math.min(max, n));

/** 1 on ordinary and large screens, less on small ones. */
export const sizeFactor = (area: Size): number => clamp(Math.min(area.w / REFERENCE.w, area.h / REFERENCE.h), MIN_SCALE, 1);

/** How much smaller the content is drawn, so that text and buttons still fit on very small screens. */
export const contentZoom = (area: Size): number => Math.min(1, sizeFactor(area) / MIN_CONTENT);

/**
 * The work area inside the window. The desk window may cover the whole monitor or only the work
 * area, and before the monitors are known the window itself is the best answer.
 */
export function workArea(monitor: MonitorInfo | undefined, window: Size): Rect {
  const whole = { x: 0, y: 0, ...window };
  if (!monitor || !monitor.scale) return whole;
  const size = (px: number) => px / monitor.scale;
  const coversMonitor = Math.abs(size(monitor.width) - window.w) < 2 && Math.abs(size(monitor.height) - window.h) < 2;
  if (!coversMonitor) return whole;
  return { x: size(monitor.workX - monitor.x), y: size(monitor.workY - monitor.y), w: size(monitor.workWidth), h: size(monitor.workHeight) };
}

/** Moves and shrinks a rectangle until it lies inside of the area. */
export function keepInside(rect: Rect, area: Rect): Rect {
  const w = Math.min(rect.w, area.w - 2 * MARGIN);
  const h = Math.min(rect.h, area.h - 2 * MARGIN);
  return {
    x: clamp(rect.x, area.x + MARGIN, area.x + area.w - MARGIN - w),
    y: clamp(rect.y, area.y + MARGIN, area.y + area.h - MARGIN - h),
    w, h,
  };
}

export function toRect(widget: Pick<WidgetInstance, 'x' | 'y' | 'w' | 'h'>, area: Rect): Rect {
  const f = sizeFactor(area);
  const r = keepInside({ x: area.x + widget.x * area.w, y: area.y + widget.y * area.h, w: widget.w * f, h: widget.h * f }, area);
  return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.w), h: Math.round(r.h) };
}

export function fromRect(rect: Rect, area: Rect): Pick<WidgetInstance, 'x' | 'y' | 'w' | 'h'> {
  const f = sizeFactor(area);
  const digits = (n: number, d: number) => Number(n.toFixed(d));
  return { x: digits((rect.x - area.x) / area.w, 5), y: digits((rect.y - area.y) / area.h, 5), w: digits(rect.w / f, 1), h: digits(rect.h / f, 1) };
}

export interface Limits { min: Size; max: Size }
export function limits(kind: string, area: Rect): Limits {
  const def = widgetDef(kind);
  const f = sizeFactor(area);
  const min = def?.min ?? { w: 80, h: 80 };
  const max = def?.max ?? { w: 1200, h: 960 };
  return { min: { w: min.w * f, h: min.h * f }, max: { w: Math.min(max.w * f, area.w - 2 * MARGIN), h: Math.min(max.h * f, area.h - 2 * MARGIN) } };
}

export const overlaps = (a: Rect, b: Rect, gap = 0): boolean =>
  a.x < b.x + b.w + gap && b.x < a.x + a.w + gap && a.y < b.y + b.h + gap && b.y < a.y + a.h + gap;

/** The free place closest to the centre. Falls back to the centre itself on a full desktop. */
export function freePlace(size: Size, others: Rect[], area: Rect): Rect {
  const centre = keepInside({ x: area.x + (area.w - size.w) / 2, y: area.y + (area.h - size.h) / 2, ...size }, area);
  const step = GRID * 4;
  let best: Rect | null = null;
  let distance = Infinity;
  for (let y = area.y + GRID * 3; y + size.h <= area.y + area.h - GRID * 3; y += step) {
    for (let x = area.x + GRID * 3; x + size.w <= area.x + area.w - GRID * 3; x += step) {
      const d = Math.hypot(x - centre.x, y - centre.y);
      const rect = { x, y, ...size };
      if (d < distance && !others.some((o) => overlaps(rect, o, GRID * 2))) {
        best = rect;
        distance = d;
      }
    }
  }
  return best ?? centre;
}

/** Beside the widget if there is room, otherwise over it, always completely visible. */
export function panelSpot(anchor: Rect, size: Size, area: Rect): { x: number; y: number } {
  const space = 14;
  const right = anchor.x + anchor.w + space;
  const left = anchor.x - space - size.w;
  const x = right + size.w <= area.x + area.w - space ? right : left >= area.x + space ? left : area.x + area.w - size.w - space;
  return { x, y: clamp(anchor.y, area.y + 16, Math.max(area.y + 16, area.y + area.h - size.h - 16)) };
}
