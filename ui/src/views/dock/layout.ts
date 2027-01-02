// Sizes of the dock. `main` runs along the screen edge, `cross` away from it.
import type { DockEdge, MonitorInfo, Rect } from '$lib/types';
import { maxGrowth } from './magnify';

export interface Metrics {
  icon: number;
  /** Icon with its share of the gaps, so the slots touch and the pointer never falls between them. */
  slot: number;
  thickness: number;
  /** Largest scale under the pointer and how far the effect reaches. */
  max: number;
  reach: number;
  /** Room along the dock that the magnification can need on each side. */
  growth: number;
  /** How far a magnified icon rises above the bar. */
  rise: number;
}

/** Distance between the bar and the screen edge. */
export const MARGIN = 8;
/** Padding at both ends of the bar. */
export const PAD = 6;
/** What stays sensitive at the screen edge while the dock is hidden. */
export const SENSOR = 2;
/** The same at an edge where the pointer does not stop, but goes on to the next monitor. */
export const INNER_SENSOR = 6;
const SHADOW = 20;

export function metrics(icon: number, magnified: boolean): Metrics {
  const slot = icon + Math.max(8, Math.round(icon * 0.2));
  const max = magnified ? 1.5 : 1;
  const reach = slot * 2.4;
  return { icon, slot, thickness: icon + 20, max, reach, growth: magnified ? maxGrowth(slot, max, reach) : 0, rise: Math.ceil(icon * (max - 1)) };
}

/** Largest icon size at which `tiles` icons and `fixed` px of other parts fit. */
export function fitIcon(wanted: number, tiles: number, fixed: number, available: number): number {
  for (let icon = wanted; icon > 20; icon--) if (tiles * metrics(icon, false).slot + fixed + 2 * PAD <= available) return icon;
  return 20;
}

export const isVertical = (edge: DockEdge): boolean => edge === 'left' || edge === 'right';

/** Whether another monitor touches this edge of a monitor. Windows lets none of them overlap. */
export function hasNeighbour(edge: DockEdge, own: MonitorInfo, monitors: readonly MonitorInfo[]): boolean {
  const besides = (m: MonitorInfo) => m.y < own.y + own.height && m.y + m.height > own.y;
  const stacked = (m: MonitorInfo) => m.x < own.x + own.width && m.x + m.width > own.x;
  const touches: Record<DockEdge, (m: MonitorInfo) => boolean> = {
    left: (m) => m.x + m.width === own.x && besides(m),
    right: (m) => m.x === own.x + own.width && besides(m),
    top: (m) => m.y + m.height === own.y && stacked(m),
    bottom: (m) => m.y === own.y + own.height && stacked(m),
  };
  return monitors.some(touches[edge]);
}

export interface WindowNeeds {
  /** Length of the resting bar. */
  bar: number;
  tooltip: { main: number; cross: number };
  menu: { main: number; cross: number } | null;
}

/** Size of the dock window, at most `screen`. Everything outside of the bar is transparent and click-through. */
export function windowSize(edge: DockEdge, m: Metrics, needs: WindowNeeds, screen: { width: number; height: number }): { width: number; height: number } {
  const above = Math.max(m.rise + needs.tooltip.cross, needs.menu ? needs.menu.cross + SHADOW : 0, SHADOW);
  const main = Math.max(needs.bar + 2 * Math.max(m.growth, SHADOW), needs.tooltip.main, needs.menu ? needs.menu.main + 2 * SHADOW : 0);
  const cross = MARGIN + m.thickness + above;
  const [width, height] = isVertical(edge) ? [cross, main] : [main, cross];
  return { width: Math.min(screen.width, Math.ceil(width)), height: Math.min(screen.height, Math.ceil(height)) };
}

/** Rectangle at the dock edge, centred along it. */
export function edgeRect(edge: DockEdge, area: { width: number; height: number }, main: number, cross: number): Rect {
  const vertical = isVertical(edge);
  const start = ((vertical ? area.height : area.width) - main) / 2;
  if (vertical) return { x: edge === 'left' ? 0 : area.width - cross, y: start, w: cross, h: main };
  return { x: start, y: edge === 'top' ? 0 : area.height - cross, w: main, h: cross };
}

export type DockMode = 'rest' | 'hover' | 'menu' | 'hidden';

export function hitRegions(edge: DockEdge, area: { width: number; height: number }, m: Metrics, bar: number, mode: DockMode, sensor = SENSOR): Rect[] {
  // The margin belongs to the dock, so throwing the pointer against the screen edge hits an icon.
  const cross = MARGIN + m.thickness;
  if (mode === 'menu') return [{ x: 0, y: 0, w: area.width, h: area.height }];
  if (mode === 'hidden') return [edgeRect(edge, area, bar, sensor)];
  return [mode === 'hover' ? edgeRect(edge, area, bar + 2 * m.growth, cross + m.rise) : edgeRect(edge, area, bar, cross)];
}

/** Keeps a box of `size` centred on `centre`, but inside of `length`. */
export const clampCentre = (centre: number, size: number, length: number, gap = 6): number =>
  Math.max(gap, Math.min(length - size - gap, centre - size / 2));
