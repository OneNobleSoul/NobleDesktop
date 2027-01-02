// Where an element of this window lies on its monitor, in CSS pixels.

import type { MonitorInfo, Rect } from '../types';

export interface Area { x: number; y: number; w: number; h: number }

const place = () => window.screen as Screen & { availLeft?: number; availTop?: number };

/** Index of the monitor with this window. Most windows belong to one and have it in their address, the others can move. */
function ownMonitor(monitors: MonitorInfo[]): number {
  const named = new URLSearchParams(location.search).get('monitor');
  if (named !== null && monitors[Number(named)]) return Number(named);
  const { availLeft = 0, availTop = 0, width, height } = place();
  // The main one begins at 0, 0.
  const main = monitors.findIndex((m) => m.primary && availLeft >= 0 && availTop >= 0 && availLeft < m.width / m.scale && availTop < m.height / m.scale);
  if (main >= 0) return main;
  const same = monitors.findIndex((m) => !m.primary && Math.abs(m.width / m.scale - width) < 2 && Math.abs(m.height / m.scale - height) < 2);
  return same >= 0 ? same : monitors.findIndex((m) => !m.primary);
}

/**
 * Position of the page on the monitor and the size of the monitor. Chromium gives both in the same
 * coordinates, also with different scale factors, so no backend call is needed.
 * `demo` is the browser preview, where the page plays the whole monitor.
 */
export function monitorView(demo: boolean, monitors: MonitorInfo[], workAreas: Rect[]): Area {
  if (demo) return { x: 0, y: 0, w: window.innerWidth, h: window.innerHeight };
  const { availLeft = 0, availTop = 0, width: w, height: h } = place();
  const index = ownMonitor(monitors);
  const [m, area] = [monitors[index], workAreas[index]];
  if (m?.primary) return { x: window.screenX, y: window.screenY, w, h };
  // Chromium only tells where the work area begins. Ours ends at a floating dock, which it does not know about.
  const inset = m && area ? { x: (area.x - m.x) / m.scale, y: (area.y - m.y) / m.scale } : { x: 0, y: 0 };
  return { x: window.screenX - availLeft + inset.x, y: window.screenY - availTop + inset.y, w, h };
}

/** What a floating dock covers of a maximized window: top, right, bottom and left in CSS pixels. */
export function belowDock(monitors: MonitorInfo[], workAreas: Rect[]): number[] {
  const index = ownMonitor(monitors);
  const [m, area] = [monitors[index], workAreas[index]];
  if (!m || !area) return [0, 0, 0, 0];
  const edges = [m.workY - area.y, area.x + area.w - m.workX - m.workWidth, area.y + area.h - m.workY - m.workHeight, m.workX - area.x];
  return edges.map((px) => Math.max(0, Math.round(px / m.scale)));
}

/** The part of the picture behind an element. Parts outside of the monitor show its edge. */
export function sourceArea(element: Area, view: Area, picture: { width: number; height: number }): Area {
  const sx = picture.width / view.w;
  const sy = picture.height / view.h;
  const w = Math.min(picture.width, Math.max(1, element.w * sx));
  const h = Math.min(picture.height, Math.max(1, element.h * sy));
  return {
    x: Math.min(picture.width - w, Math.max(0, (element.x + view.x) * sx)),
    y: Math.min(picture.height - h, Math.max(0, (element.y + view.y) * sy)),
    w,
    h,
  };
}
