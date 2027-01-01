import type { Component } from 'svelte';
import type { GuestWidget, LocalText, WidgetInstance } from '../types';
import { deviceWidgets } from './defs/device';
import { dailyWidgets } from './defs/daily';
import { gameWidgets } from './defs/games';
import { timeWidgets } from './defs/time';
import { guestDef, guestDefs, guestId } from './guests.svelte';

/** In the order of the galleries. */
export const WIDGET_KINDS = [
  'clock', 'analogClock', 'calendar', 'weather', 'tasks', 'note', 'habits', 'water', 'board', 'reminders', 'reading', 'focus', 'media', 'system',
  'network', 'disks', 'mixer', 'clipboard', 'shelf', 'photo', 'countdown', 'worldClock', 'launcher', 'messages', 'moon', 'quote',
  'playtime', 'crosshair', 'agents',
] as const;
export type WidgetKind = (typeof WIDGET_KINDS)[number];

export interface WidgetProps {
  widget: WidgetInstance;
  /** Saves options of this widget. */
  onconfig: (config: Record<string, unknown>) => void;
}

/** Options shown in the hub and in the edit mode of the desk. */
export type ConfigField = {
  /** Shown only while another option has this value. */
  when?: { key: string; value: string };
} & (
  | { key: string; type: 'text' | 'date' | 'image' | 'timezone'; label: LocalText; default: string }
  | { key: string; type: 'toggle'; label: LocalText; default: boolean }
  | { key: string; type: 'number'; label: LocalText; default: number; min: number; max: number }
  | { key: string; type: 'choice'; label: LocalText; default: string; options: { value: string; label: LocalText }[] }
  /** Several lines of text in one string. */
  | { key: string; type: 'lines'; label: LocalText; hint: LocalText; default: string }
);

export interface WidgetDef {
  /** One of `WIDGET_KINDS`, or `guest-<id>`. */
  kind: string;
  name: LocalText;
  description: LocalText;
  icon: Component;
  size: { w: number; h: number };
  min: { w: number; h: number };
  max: { w: number; h: number };
  config: ConfigField[];
  /** The widget draws its own shape, so it gets no surface. */
  floats?: (widget: WidgetInstance) => boolean;
  /** Set for a widget from a file. */
  guest?: GuestWidget;
  load: () => Promise<{ default: Component<WidgetProps> }>;
}

const byKind = new Map<string, WidgetDef>([...timeWidgets, ...dailyWidgets, ...deviceWidgets, ...gameWidgets].map((d) => [d.kind, d]));

/** The built-in ones. */
export const widgetDefs: WidgetDef[] = WIDGET_KINDS.flatMap((kind) => byKind.get(kind) ?? []);
export const widgetDef = (kind: string): WidgetDef | undefined => byKind.get(kind) ?? guestDef(kind);
/** For messages and lists. A widget from a file that is not installed has only its id. */
export const widgetName = (kind: string): LocalText => widgetDef(kind)?.name ?? guestId(kind) ?? kind;
/** With the ones from files. Follows what is installed. */
export const allWidgets = (): WidgetDef[] => [...widgetDefs, ...guestDefs()];
