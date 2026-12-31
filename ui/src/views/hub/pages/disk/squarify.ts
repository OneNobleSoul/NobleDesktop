export interface Tile<T> { item: T; x: number; y: number; w: number; h: number }

/**
 * Squarified treemap (Bruls, Huizing, van Wijk 2000): areas follow the weight and tiles stay
 * close to squares. `items` have to be sorted from large to small.
 */
export function squarify<T>(items: readonly T[], weight: (item: T) => number, width: number, height: number): Tile<T>[] {
  const list = items.filter((i) => weight(i) > 0);
  const total = list.reduce((n, i) => n + weight(i), 0);
  if (!total || width <= 0 || height <= 0) return [];
  const area = (i: T) => (weight(i) / total) * width * height;

  const tiles: Tile<T>[] = [];
  let free = { x: 0, y: 0, w: width, h: height };
  let row: T[] = [];
  let sum = 0;

  /** Worst relation of the sides in a row of this content. */
  const worst = (first: number, last: number, all: number): number => {
    const side = Math.min(free.w, free.h) ** 2;
    return Math.max((side * first) / (all * all), (all * all) / (side * last));
  };
  const place = () => {
    const across = free.w >= free.h;
    const depth = sum / (across ? free.h : free.w);
    let at = across ? free.y : free.x;
    for (const item of row) {
      const length = area(item) / depth;
      tiles.push(across ? { item, x: free.x, y: at, w: depth, h: length } : { item, x: at, y: free.y, w: length, h: depth });
      at += length;
    }
    free = across ? { ...free, x: free.x + depth, w: free.w - depth } : { ...free, y: free.y + depth, h: free.h - depth };
    row = [];
    sum = 0;
  };

  for (const item of list) {
    const a = area(item);
    if (row.length && worst(area(row[0]!), a, sum + a) > worst(area(row[0]!), area(row.at(-1)!), sum)) place();
    row.push(item);
    sum += a;
  }
  if (row.length) place();
  return tiles;
}
