import type { DockStyle, Env, MonitorInfo, Rect } from '$lib/types';
import { workArea } from '../../desk/layout';

export interface Size { width: number; height: number }
export interface Spot { left: number; top: number }

const STILL_WIDTHS = [240, 360, 640, 960, 1440];

/** Rounds up to a few fixed sizes, so resizing the window does not render every still again. */
export function stillSize(width: number, height: number, ratio: number): Size {
  if (width <= 0 || height <= 0) return { width: 0, height: 0 };
  const wanted = width * Math.min(ratio, 2);
  const w = STILL_WIDTHS.find((s) => s >= wanted) ?? STILL_WIDTHS.at(-1)!;
  return { width: w, height: Math.round((w * height) / width) };
}

export const primaryMonitor = (env: Pick<Env, 'monitors'>): MonitorInfo | undefined => env.monitors.find((m) => m.primary) ?? env.monitors[0];

/** Desktop of the main monitor in CSS pixels, limited to shapes a miniature can show. */
export function deskSize(env: Pick<Env, 'monitors'>): Size {
  const m = primaryMonitor(env);
  if (!m || m.width <= 0 || m.height <= 0) return { width: 1920, height: 1080 };
  const width = Math.max(1280, m.width / (m.scale || 1));
  const aspect = Math.min(21 / 9, Math.max(4 / 3, m.width / m.height));
  return { width: Math.round(width), height: Math.round(width / aspect) };
}

/** Part of the desk that belongs to widgets, without the taskbar. */
export function deskArea(env: Pick<Env, 'monitors'>): Rect {
  const { width, height } = deskSize(env);
  return workArea(primaryMonitor(env), { w: width, h: height });
}

export const dockThickness = (dock: Pick<DockStyle, 'iconSize'>): number => Math.round(dock.iconSize * 1.42);

/** The companion sits on the dock, or on the lower edge when the dock is elsewhere. */
export function companionSpot(dock: DockStyle | null, size: number, desk: Size): Spot {
  const onDock = dock?.edge === 'bottom';
  const floor = desk.height - (onDock ? dockThickness(dock) + 10 : 0);
  const right = dock?.edge === 'right' ? dockThickness(dock) + 40 : 0;
  return { left: desk.width * (onDock ? 0.6 : 0.8) - right - size / 2, top: floor - size };
}
