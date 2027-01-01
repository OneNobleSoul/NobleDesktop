// Reads the LRC format: `[01:12.50]Text`. The texts come from strangers, so whatever makes no
// sense is skipped instead of failing.
import type { LyricLine } from './lyrics.svelte';

const MAX_LINES = 2000;
const MAX_TEXT = 300;
/** Between two voices that start at the same moment. */
const BOTH = ' / ';

/** `[mm:ss]`, `[mm:ss.xx]` or `[hh:mm:ss.xxx]` at the start of a line. */
const STAMP = /^\s*\[(?:(\d{1,2}):)?(\d{1,3}):(\d{1,2})(?:[.,](\d{1,3}))?\d*\]/;
const OFFSET = /^\s*\[offset:\s*([+-]?\d{1,7})\s*\]/i;
/** Times of single words inside of a line. */
const WORD_STAMP = /<\d{1,3}:\d{1,2}(?:[.:]\d{1,3})?>/g;

/** Lines in the order they are sung. An empty text marks a part without singing. */
export function parseLrc(source: string): LyricLine[] {
  const lines: LyricLine[] = [];
  let offset = 0;
  for (const row of source.replace(/^\uFEFF/, '').split(/\r\n?|\n/)) {
    offset = Number(OFFSET.exec(row)?.[1] ?? offset);
    const times: number[] = [];
    let text = row;
    for (let stamp = STAMP.exec(text); stamp; stamp = STAMP.exec(text)) {
      const [whole, hours = 0, minutes, seconds, fraction = 0] = stamp;
      if (Number(seconds) < 60) times.push((Number(hours) * 3600 + Number(minutes) * 60 + Number(seconds)) * 1000 + Math.round(Number(`0.${fraction}`) * 1000));
      text = text.slice(whole.length);
    }
    text = text.replace(WORD_STAMP, ' ').replace(/\s+/g, ' ').trim().slice(0, MAX_TEXT);
    for (const at of times) lines.push({ at, text });
    if (lines.length >= MAX_LINES) break;
  }

  const sorted: LyricLine[] = [];
  // A positive offset means that the text comes sooner.
  for (const { at, text } of lines.map((l) => ({ ...l, at: Math.max(0, l.at - offset) })).sort((a, b) => a.at - b.at)) {
    const last = sorted.at(-1);
    if (last?.at === at) {
      if (text && !last.text.split(BOTH).includes(text)) last.text = last.text ? last.text + BOTH + text : text;
    } else if (text || last?.text) sorted.push({ at, text });
  }
  return sorted;
}
