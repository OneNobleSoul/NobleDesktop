// Pen strokes. Points are stored flat as x, y and pressure (0..1).

/** Pressure of devices that do not measure any. */
export const EVEN = 0.5;
/** Share of the way to the pointer a line follows at once. The rest smooths out a shaky hand. */
const FOLLOW = 0.65;

const round = (n: number) => Math.round(n * 100) / 100;

/** Adds a point to a stroke that is being drawn. Returns whether it was far enough from the last one. */
export function extend(points: number[], x: number, y: number, pressure: number, distance: number): boolean {
  const n = points.length;
  if (!n) {
    points.push(round(x), round(y), round(pressure));
    return true;
  }
  const [lastX, lastY, lastP] = [points[n - 3]!, points[n - 2]!, points[n - 1]!];
  const nextX = lastX + (x - lastX) * FOLLOW;
  const nextY = lastY + (y - lastY) * FOLLOW;
  if (Math.hypot(nextX - lastX, nextY - lastY) < distance) return false;
  points.push(round(nextX), round(nextY), round(lastP + (pressure - lastP) * FOLLOW));
  return true;
}

/** Ends the stroke exactly where the pointer left. */
export function finish(points: number[], x: number, y: number): void {
  const n = points.length;
  if (!n || Math.hypot(x - points[n - 3]!, y - points[n - 2]!) < 0.01) return;
  points.push(round(x), round(y), points[n - 1]!);
}

export const radiusOf = (size: number, pressure: number): number => (size / 2) * (0.4 + 1.2 * pressure);

export interface StrokePath { d: string; /** An area to fill, or a line to draw with the size of the pen. */ filled: boolean }

const f = (n: number) => String(Math.round(n * 100) / 100);

export function strokePath(points: number[], size: number): StrokePath {
  if (points.length < 3) return { d: '', filled: false };
  const pressures = points.filter((_, i) => i % 3 === 2);
  const even = pressures.every((p) => Math.abs(p - EVEN) < 0.02);
  return even ? { d: line(points), filled: false } : { d: outline(points, size), filled: true };
}

/** Curves through the middle of neighbouring points, which hides the corners. */
function line(p: number[]): string {
  let d = `M${f(p[0]!)} ${f(p[1]!)}`;
  if (p.length === 3) return `${d}h0`;
  for (let i = 3; i < p.length - 3; i += 3) d += `Q${f(p[i]!)} ${f(p[i + 1]!)} ${f((p[i]! + p[i + 3]!) / 2)} ${f((p[i + 1]! + p[i + 4]!) / 2)}`;
  return `${d}L${f(p.at(-3)!)} ${f(p.at(-2)!)}`;
}

/** All parts turn the same way. Where they overlap they would cut holes into each other otherwise. */
const circle = (x: number, y: number, r: number) =>
  `M${f(x - r)} ${f(y)}a${f(r)} ${f(r)} 0 1 0 ${f(2 * r)} 0a${f(r)} ${f(r)} 0 1 0 ${f(-2 * r)} 0Z`;

interface Spot { x: number; y: number; r: number }

/** A line whose width changes: a disc at every point, and the space between two of them. */
function outline(p: number[], size: number): string {
  const spots: Spot[] = [];
  const at = (i: number) => ({ x: p[i]!, y: p[i + 1]!, r: radiusOf(size, p[i + 2]!) });
  const between = (a: Spot, b: Spot, share: number): Spot => ({ x: a.x + (b.x - a.x) * share, y: a.y + (b.y - a.y) * share, r: a.r + (b.r - a.r) * share });
  spots.push(at(0));
  // The same curves as in `line`, cut into pieces that are too short to show corners.
  for (let i = 3; i < p.length - 3; i += 3) {
    const point = at(i);
    const [from, to] = [i === 3 ? spots[0]! : between(at(i - 3), point, 0.5), between(point, at(i + 3), 0.5)];
    const length = Math.hypot(point.x - from.x, point.y - from.y) + Math.hypot(to.x - point.x, to.y - point.y);
    const steps = Math.min(8, Math.ceil(length / (3 + point.r)));
    for (let step = 1; step <= steps; step++) spots.push(between(between(from, point, step / steps), between(point, to, step / steps), step / steps));
  }
  if (p.length > 3) spots.push(at(p.length - 3));
  let d = '';
  spots.forEach(({ x, y, r }, i) => {
    d += circle(x, y, r);
    const next = spots[i + 1];
    const length = next && Math.hypot(next.x - x, next.y - y);
    if (!next || !length) return;
    const across = { x: -(next.y - y) / length, y: (next.x - x) / length };
    const corner = (from: typeof next, side: number) => `${f(from.x + across.x * from.r * side)} ${f(from.y + across.y * from.r * side)}`;
    d += `M${corner({ x, y, r }, 1)}L${corner(next, 1)}L${corner(next, -1)}L${corner({ x, y, r }, -1)}Z`;
  });
  return d;
}
