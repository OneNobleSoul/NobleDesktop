/** Repeating value noise: the lattice wraps after `period` cells horizontally. */
export function noise(x: number, y: number, period: number, seed: number): number {
  const xi = Math.floor(x);
  const yi = Math.floor(y);
  const fx = x - xi;
  const fy = y - yi;
  const u = fx * fx * (3 - 2 * fx);
  const v = fy * fy * (3 - 2 * fy);
  const at = (cx: number, cy: number): number => {
    let n = (((cx % period) + period) % period) * 374761393 + cy * 668265263 + seed * 1274126177;
    n = Math.imul(n ^ (n >>> 13), 1274126177);
    return ((n ^ (n >>> 16)) >>> 0) / 4294967295;
  };
  const top = at(xi, yi) + (at(xi + 1, yi) - at(xi, yi)) * u;
  const bottom = at(xi, yi + 1) + (at(xi + 1, yi + 1) - at(xi, yi + 1)) * u;
  return top + (bottom - top) * v;
}
