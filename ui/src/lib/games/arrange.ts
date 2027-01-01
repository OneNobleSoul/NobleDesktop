const TILE = { w: 116, h: 108 };
const GAP = 10;

const fits = (room: number, tile: number): number => Math.floor((room + GAP) / (tile + GAP));

/** Columns and rows that show as many tiles as possible, and no more places than needed. Without room for one it is a single tile. */
export function arrange(count: number, width: number, height: number): { columns: number; rows: number } {
  const [columns, rows] = [fits(width, TILE.w), fits(height, TILE.h)];
  if (count < 2 || columns < 1 || rows < 1) return { columns: 1, rows: 1 };
  let best = { columns, rows };
  let most = 0;
  for (let c = 1; c <= columns; c++) {
    const r = Math.ceil(count / c);
    // Large tiles first. Of two that are equal the one with fewer empty places.
    const score = Math.min(width / c, height / r) - (c * r - count);
    if (r <= rows && score > most) {
      best = { columns: c, rows: r };
      most = score;
    }
  }
  return best;
}
