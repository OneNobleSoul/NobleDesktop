// Line breaks of texts and sticky notes. The board, its export and the hit test use the same ones.
import type { BoardItem } from '$lib/types';

export type TextItem = Extract<BoardItem, { type: 'text' | 'sticky' }>;

/** The same in every look, or a text would need another size after changing it. */
export const FAMILY = "'Nunito Variable', 'Segoe UI', sans-serif";
export const LINE = 1.3;
const WEIGHT = 600;
export const fontOf = (size: number): string => `${WEIGHT} ${size}px ${FAMILY}`;

/** Free space around the text of a sticky note, as a share of its width. */
const PADDING = 0.08;
/** A note is this high at least, compared to its width. */
const NOTE_HEIGHT = 0.8;

export type Measure = (text: string) => number;
export interface TextLayout { lines: string[]; width: number; height: number; padding: number }

/** Width of a text at a size of 100 pixels. Wrapping scales it, so every size breaks the same way. Tests have no canvas and get an estimate. */
const measure100: Measure = (() => {
  let context: CanvasRenderingContext2D | null | undefined;
  return (text) => {
    context ??= typeof OffscreenCanvas === 'undefined' ? null : (document.createElement('canvas').getContext('2d') ?? null);
    if (!context) return text.length * 55;
    context.font = fontOf(100);
    return context.measureText(text).width;
  };
})();

/** Breaks at spaces and inside of words that are longer than a line. `width` 0 keeps every line whole. */
export function wrap(text: string, width: number, measure: Measure): string[] {
  const lines: string[] = [];
  for (const paragraph of text.replace(/\r\n?/g, '\n').replaceAll('\t', '    ').split('\n')) {
    if (!width || measure(paragraph) <= width) {
      lines.push(paragraph);
      continue;
    }
    let line = '';
    for (const word of paragraph.split(/(?<=\s)(?=\S)/)) {
      if (measure((line + word).trimEnd()) <= width) {
        line += word;
        continue;
      }
      if (line.trim()) lines.push(line.trimEnd());
      line = '';
      for (const char of word) {
        if (line && measure((line + char).trimEnd()) > width) {
          lines.push(line);
          line = '';
        }
        line += char;
      }
    }
    lines.push(line.trimEnd());
  }
  return lines;
}

let cache = new WeakMap<TextItem, TextLayout>();
/** Measured with a replacement font until the real one is there. */
export const forgetLayouts = (): void => void (cache = new WeakMap());

export function layoutOf(item: TextItem): TextLayout {
  let layout = cache.get(item);
  if (!layout) {
    const scale = item.size / 100;
    const padding = item.type === 'sticky' ? item.w * PADDING : 0;
    const space = item.type === 'sticky' ? item.w - 2 * padding : item.w;
    // Rounding must not push the last word of a line that fits exactly to the next one.
    const lines = wrap(item.text, space && space / scale + 0.5, measure100);
    const text = lines.length * item.size * LINE;
    layout = item.type === 'sticky'
      ? { lines, padding, width: item.w, height: Math.max(item.w * NOTE_HEIGHT, text + 2 * padding) }
      : { lines, padding, width: item.w || Math.max(item.size * 0.5, ...lines.map((line) => measure100(line) * scale)), height: text };
    cache.set(item, layout);
  }
  return layout;
}
