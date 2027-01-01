// Numerals made of dots, five wide and seven high. Every number is one row, its bits are the dots from left to right.
const DIGITS = [
  [14, 17, 17, 17, 17, 17, 14], [4, 12, 4, 4, 4, 4, 14], [14, 17, 1, 2, 4, 8, 31], [31, 2, 4, 2, 1, 17, 14], [2, 6, 10, 18, 31, 2, 2],
  [31, 16, 30, 1, 1, 17, 14], [6, 8, 16, 30, 17, 17, 14], [31, 1, 2, 4, 8, 8, 8], [14, 17, 17, 14, 17, 17, 14], [14, 17, 17, 15, 1, 2, 12],
];
const COLON = [0, 0, 1, 0, 1, 0, 0];

export const ROWS = 7;
const DIGIT_WIDTH = 5;

/** `lit` holds the state of all dots, row by row. */
export interface DotText { columns: number; lit: boolean[] }

/** Digits, colons and spaces. Anything else counts as a space. */
export function dotText(text: string): DotText {
  const glyphs = [...text].map((c) => (c === ':' ? { width: 1, rows: COLON } : { width: DIGIT_WIDTH, rows: DIGITS[c === ' ' ? -1 : Number(c)] }));
  const rows = Array.from({ length: ROWS }, (_, row) =>
    glyphs.flatMap(({ width, rows: bits }, i) => [...(i ? [false] : []), ...Array.from({ length: width }, (_, x) => (((bits?.[row] ?? 0) >> (width - 1 - x)) & 1) === 1)]));
  return { columns: rows[0]?.length ?? 0, lit: rows.flat() };
}
