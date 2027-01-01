import { formatNumber } from '../../state/i18n.svelte';

/** Speed split into number and unit. Bits count in thousands, bytes like the file manager. */
export function rate(bytesPerSec: number, unit: 'bytes' | 'bits'): { value: string; unit: string } {
  const [step, names] = unit === 'bits' ? ([1000, ['kbit/s', 'Mbit/s', 'Gbit/s']] as const) : ([1024, ['KB/s', 'MB/s', 'GB/s']] as const);
  let n = (Math.max(0, bytesPerSec) * (unit === 'bits' ? 8 : 1)) / step;
  let i = 0;
  while (n >= step * 0.9995 && i < names.length - 1) {
    n /= step;
    i++;
  }
  return { value: formatNumber(n, i > 0 && n < 100 ? 1 : 0), unit: names[i]! };
}

/** Points of a sparkline in a box of `slots - 1` by 100. New values enter on the right. */
export function sparkPoints(values: number[], max: number, slots: number, flip = false): string {
  const start = slots - values.length;
  return values
    .map((v, i) => {
      const height = Math.min(1, Math.max(0, v / (max || 1))) * 96;
      return `${start + i},${(flip ? height : 100 - height).toFixed(1)}`;
    })
    .join(' ');
}

/** A calm scale: the next step above the highest value, so the graph does not jump all the time. */
export function scaleMax(values: number[], floor: number): number {
  let max = floor;
  const top = Math.max(0, ...values);
  while (max < top) max *= 2;
  return max;
}
