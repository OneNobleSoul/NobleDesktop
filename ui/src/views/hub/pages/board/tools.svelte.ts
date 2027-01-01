// The chosen tool, its colour and size. Kept while the hub is open, also from one board to the next.
import type { Component } from 'svelte';
import Circle from '@lucide/svelte/icons/circle';
import Eraser from '@lucide/svelte/icons/eraser';
import MousePointer2 from '@lucide/svelte/icons/mouse-pointer-2';
import MoveUpRight from '@lucide/svelte/icons/move-up-right';
import PenLine from '@lucide/svelte/icons/pen-line';
import Square from '@lucide/svelte/icons/square';
import StickyNote from '@lucide/svelte/icons/sticky-note';
import Type from '@lucide/svelte/icons/type';
import { sizeKind, type Ink, type SizeKind } from './ink';

export const TOOLS = [
  { id: 'select', key: 'V', icon: MousePointer2 },
  { id: 'pen', key: 'P', icon: PenLine },
  { id: 'eraser', key: 'E', icon: Eraser },
  { id: 'text', key: 'T', icon: Type },
  { id: 'sticky', key: 'N', icon: StickyNote },
  { id: 'arrow', key: 'A', icon: MoveUpRight },
  { id: 'rect', key: 'R', icon: Square },
  { id: 'ellipse', key: 'O', icon: Circle },
] as const satisfies readonly { id: string; key: string; icon: Component }[];
export type Tool = (typeof TOOLS)[number]['id'];

interface Style {
  tool: Tool;
  color: Ink;
  /** Notes keep their own colour, black on white would be a poor start for them. */
  noteColor: Ink;
  /** 0, 1 or 2 for S, M and L. */
  size: Record<SizeKind, number>;
  filled: boolean;
}

export const style = $state<Style>({ tool: 'select', color: 'ink', noteColor: 'yellow', size: { stroke: 1, line: 1, text: 1, sticky: 1 }, filled: false });

/** What a tool draws, as size kind. Undefined for tools without colour. */
export const kindOf = (tool: Tool): SizeKind | undefined => (tool === 'select' || tool === 'eraser' ? undefined : sizeKind(tool === 'pen' ? 'stroke' : tool));
export const colorFor = (kind: SizeKind): Ink => (kind === 'sticky' ? style.noteColor : style.color);
