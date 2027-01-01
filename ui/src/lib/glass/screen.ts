// Where an element of this window lies on its monitor, in CSS pixels.

import type { MonitorInfo } from '../types';

export interface Area { x: number; y: number; w: number; h: number }

const place = () => window.screen as Screen & { availLeft?: number; availTop?: number };

/** The main monitor, if this window is on it. It begins at 0, 0. */
function mainBelow(monitors: MonitorInfo[]): MonitorInfo | undefined {
  const { availLeft = 0, availTop = 0 } = place();
  return monitors.find((m) => m.primary && availLeft >= 0 && availTop >= 0 && availLeft < m.width / m.scale && availTop < m.height / m.scale);
}

/**
 * Position of the page on the monitor and the size of the monitor. Chromium gives both in the same
 * coordinates, also with different scale factors, so no backend call is needed.
 * `demo` is the browser preview, where the page plays the whole monitor.
 */
export function monitorView(demo: boolean, monitors: MonitorInfo[]): Area {
  if (demo) return { x: 0, y: 0, w: window.innerWidth, h: window.innerHeight };
  const { availLeft = 0, availTop = 0, width: w, height: h } = place();
  // The work area says nothing about the place of the main monitor: a floating dock is taken off
  // there, but Chromium does not know about it.
  if (mainBelow(monitors)) return { x: window.screenX, y: window.screenY, w, h };
  const others = monitors.filter((m) => !m.primary);
  const m = others.find((x) => Math.abs(x.width / x.scale - w) < 2 && Math.abs(x.height / x.scale - h) < 2) ?? others[0];
  const taskbar = m ? { x: (m.workX - m.x) / m.scale, y: (m.workY - m.y) / m.scale } : { x: 0, y: 0 };
  return { x: window.screenX - availLeft + taskbar.x, y: window.screenY - availTop + taskbar.y, w, h };
}

/** What a floating dock covers of a maximized window: top, right, bottom and left in CSS pixels. */
export function belowDock(monitors: MonitorInfo[]): number[] {
  const main = mainBelow(monitors);
  if (!main) return [0, 0, 0, 0];
  const { availLeft = 0, availTop = 0, availWidth, availHeight } = place();
  const { scale, workX, workY, workWidth, workHeight } = main;
  const edges = [workY / scale - availTop, availLeft + availWidth - (workX + workWidth) / scale, availTop + availHeight - (workY + workHeight) / scale, workX / scale - availLeft];
  // Less than a pixel is only the rounding of Chromium.
  return edges.map((px) => (px > 1 ? Math.round(px) : 0));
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
