/** Place of a picture in percent of the whole area. */
export interface Tile { x: number; y: number; w: number; h: number }

/** Splits the list into `rows` parts of about the same total. Every part gets at least one entry. */
function split(ratios: readonly number[], rows: number): number[][] {
  const goal = ratios.reduce((sum, r) => sum + r, 0) / rows;
  const parts: number[][] = [];
  let used = 0;
  let taken = 0;
  for (let row = 0; row < rows; row++) {
    const last = ratios.length - (rows - row - 1);
    let end = taken + 1;
    while (end < last && used + ratios.slice(taken, end).reduce((s, r) => s + r, 0) + ratios[end]! / 2 <= goal * (row + 1)) end++;
    if (row === rows - 1) end = ratios.length;
    const part = ratios.slice(taken, end);
    parts.push(part);
    used += part.reduce((s, r) => s + r, 0);
    taken = end;
  }
  return parts;
}

/**
 * Fills an area with pictures of these proportions, row by row and without gaps at the edges.
 * It takes the number of rows for which the least of the pictures is cut off.
 */
export function mosaic(ratios: readonly number[], width: number, height: number, gap: number): Tile[] {
  if (!ratios.length || width <= 0 || height <= 0) return [];
  const safe = ratios.map((r) => (Number.isFinite(r) ? Math.min(4, Math.max(0.25, r)) : 1));
  let best: { rows: number[][]; heights: number[]; cost: number } | undefined;
  for (let n = 1; n <= safe.length; n++) {
    const rows = split(safe, n);
    const natural = rows.map((row) => Math.max(1, width - gap * (row.length - 1)) / row.reduce((s, r) => s + r, 0));
    const scale = Math.max(1, height - gap * (n - 1)) / natural.reduce((s, h) => s + h, 0);
    const cost = Math.abs(Math.log(scale));
    if (!best || cost < best.cost) best = { rows, heights: natural.map((h) => h * scale), cost };
  }
  const { rows, heights } = best!;
  const tiles: Tile[] = [];
  let y = 0;
  rows.forEach((row, i) => {
    const h = heights[i]!;
    const unit = Math.max(1, width - gap * (row.length - 1)) / row.reduce((s, r) => s + r, 0);
    let x = 0;
    for (const ratio of row) {
      tiles.push({ x: (x / width) * 100, y: (y / height) * 100, w: ((ratio * unit) / width) * 100, h: (h / height) * 100 });
      x += ratio * unit + gap;
    }
    y += h + gap;
  });
  return tiles;
}
