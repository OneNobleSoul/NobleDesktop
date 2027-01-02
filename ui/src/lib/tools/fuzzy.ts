// Fuzzy search for the palette. Works on short labels, not on documents.

export interface Match {
  score: number;
  /** Matched parts of the text as [start, end). */
  ranges: [number, number][];
}

/** Lower case without accents. Keeps the length, so positions fit the original text. */
export function fold(text: string): string {
  if (/^[\x00-\x7f]*$/.test(text)) return text.toLowerCase();
  let out = '';
  for (let i = 0; i < text.length; i++) out += (text[i]!.normalize('NFD')[0] ?? text[i]!).toLowerCase()[0] ?? text[i]!;
  return out;
}

const isLetter = (c: string) => c.toLowerCase() !== c.toUpperCase();
const isDigit = (c: string) => c >= '0' && c <= '9';

/** True where a word begins: after a separator, at a capital or at the first digit. */
function startsWord(text: string, i: number): boolean {
  if (i === 0) return true;
  const [before, here] = [text[i - 1]!, text[i]!];
  if (!isLetter(before) && !isDigit(before)) return true;
  if (isDigit(here)) return !isDigit(before);
  return isLetter(here) && here !== here.toLowerCase() && before === before.toLowerCase();
}

function matchWord(word: string, text: string, folded: string): Match | null {
  let at = folded.indexOf(word);
  let inside = -1;
  while (at >= 0) {
    if (startsWord(text, at)) {
      const whole = at + word.length === text.length || startsWord(text, at + word.length);
      return { score: (at === 0 ? 100 : 80) + (whole ? 8 : 0), ranges: [[at, at + word.length]] };
    }
    if (inside < 0) inside = at;
    at = folded.indexOf(word, at + 1);
  }
  if (inside >= 0) return { score: 55, ranges: [[inside, inside + word.length]] };
  return word.length > 1 ? matchLetters(word, text, folded) : null;
}

/** Letters in order, for example `vsc` in `Visual Studio Code`. Prefers beginnings of words. */
function matchLetters(word: string, text: string, folded: string): Match | null {
  const ranges: [number, number][] = [];
  let from = 0;
  let starts = 0;
  for (const letter of word) {
    let hit = -1;
    for (let i = folded.indexOf(letter, from); i >= 0; i = folded.indexOf(letter, i + 1)) {
      if (hit < 0) hit = i;
      if (i === from || startsWord(text, i)) {
        hit = i;
        break;
      }
    }
    if (hit < 0) return null;
    if (startsWord(text, hit)) starts++;
    const last = ranges.at(-1);
    if (last && last[1] === hit) last[1] = hit + 1;
    else ranges.push([hit, hit + 1]);
    from = hit + 1;
  }
  // Letters scattered over the whole label are noise, not a match.
  if (starts < ranges.length && ranges.length > Math.max(2, word.length / 2)) return null;
  if (!startsWord(text, ranges[0]![0])) return null;
  return { score: 20 + (30 * starts) / word.length, ranges };
}

/** Every word of the query has to appear, in any order. */
export function fuzzy(query: string, text: string): Match | null {
  const words = fold(query).split(' ').filter(Boolean);
  if (!words.length) return { score: 0, ranges: [] };
  const folded = fold(text);
  let score = 0;
  const ranges: [number, number][] = [];
  for (const word of words) {
    const match = matchWord(word, text, folded);
    if (!match) return null;
    score += match.score;
    ranges.push(...match.ranges);
  }
  return { score: score / words.length - Math.min(10, text.length / 12), ranges: joinRanges(ranges) };
}

export function joinRanges(ranges: [number, number][]): [number, number][] {
  const out: [number, number][] = [];
  for (const [start, end] of ranges.sort((a, b) => a[0] - b[0])) {
    const last = out.at(-1);
    if (last && start <= last[1]) last[1] = Math.max(last[1], end);
    else out.push([start, end]);
  }
  return out;
}

/** Splits a text into plain and highlighted parts. */
export function highlight(text: string, ranges: [number, number][]): { text: string; hit: boolean }[] {
  const parts: { text: string; hit: boolean }[] = [];
  let at = 0;
  for (const [start, end] of ranges) {
    if (start > at) parts.push({ text: text.slice(at, start), hit: false });
    parts.push({ text: text.slice(start, end), hit: true });
    at = end;
  }
  if (at < text.length) parts.push({ text: text.slice(at), hit: false });
  return parts;
}
