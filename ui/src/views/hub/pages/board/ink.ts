// Colours of the board. Items store the name of a colour, and the paper decides how it looks,
// so everything stays readable when the paper changes.
import type { BoardPaper, Palette } from '$lib/types';

export const INKS = ['ink', 'red', 'orange', 'yellow', 'green', 'blue', 'violet', 'pink'] as const;
export type Ink = (typeof INKS)[number];
export type Tone = 'light' | 'dark';

const lines: Record<Tone, Record<Ink, string>> = {
  light: { ink: '#1f2430', red: '#d0353b', orange: '#c4580d', yellow: '#a07800', green: '#1d8548', blue: '#2566d4', violet: '#7845cf', pink: '#c5317c' },
  dark: { ink: '#f3f5f9', red: '#ff8080', orange: '#ffa85c', yellow: '#ffdb57', green: '#72dd90', blue: '#86b9ff', violet: '#bfa6ff', pink: '#ff94ca' },
};
/** Sticky notes look the same on every paper. */
const notes: Record<Ink, string> = {
  ink: '#eceef2', red: '#ffcac5', orange: '#ffdab1', yellow: '#ffec9c', green: '#c8f0c8', blue: '#c6dfff', violet: '#dfd2fc', pink: '#ffd1e7',
};
export const NOTE_TEXT = '#23252d';
/** Opacity of a filled shape. Text and pictures below stay visible. */
export const FILL = 0.22;

const known = (color: string): Ink => (INKS.includes(color as Ink) ? (color as Ink) : 'ink');
export const lineColor = (color: string, tone: Tone): string => lines[tone][known(color)];
export const noteColor = (color: string): string => notes[known(color)];

export interface PaperStyle {
  background: string;
  tone: Tone;
  /** Repeated every `GRID` units of the board. */
  pattern?: { kind: 'dots' | 'lines'; color: string };
}
const GRID = 24;

export function paperStyle(paper: BoardPaper, palette: Palette): PaperStyle {
  switch (paper) {
    case 'dark': return { background: '#15181f', tone: 'dark' };
    case 'white': return { background: '#ffffff', tone: 'light' };
    case 'blueprint': return { background: '#14386a', tone: 'dark', pattern: { kind: 'lines', color: '#ffffff' } };
    // These two follow the look.
    case 'dots': return { background: palette.bg, tone: palette.scheme, pattern: { kind: 'dots', color: palette.text } };
    case 'glass': return { background: palette.surface, tone: palette.scheme };
  }
}

/** Distance of the pattern on the board, doubled or halved so that it never gets too dense or too wide on the screen. */
export function gridStep(zoom: number): number {
  let step = GRID;
  while (step * zoom < 16) step *= 2;
  while (step * zoom > 56) step /= 2;
  return step;
}

/** Sizes S, M and L. The number means the width of a line or the height of the letters. */
const sizes = { stroke: [3, 7, 16], line: [3, 6, 12], text: [20, 32, 56], sticky: [16, 22, 30] } as const;
export type SizeKind = keyof typeof sizes;
export const sizeKind = (type: string): SizeKind => (type === 'stroke' || type === 'text' || type === 'sticky' ? type : 'line');
export const sizeOf = (kind: SizeKind, step: number): number => sizes[kind][step] ?? sizes[kind][1];
/** The button that belongs to a size, which may be anything after resizing a text. */
export const nearestStep = (kind: SizeKind, size: number): number =>
  sizes[kind].reduce((best, s, i) => (Math.abs(Math.log(s / size)) < Math.abs(Math.log(sizes[kind][best]! / size)) ? i : best), 0);
