// Magnification of the dock as pure math. The point under the pointer never moves,
// everything else makes room. So icons do not jump and never overlap.

export interface Slots {
  count: number;
  /** Rest position and length along the dock. */
  start: Float64Array;
  size: Float64Array;
  /** 1 for icons, 0 for parts that only move, like the clock. */
  grows: Uint8Array;
  /** Results: movement of the centre and scale. */
  shift: Float64Array;
  scale: Float64Array;
  /** Growth of the bar before the first and after the last slot. */
  before: number;
  after: number;
}

export const createSlots = (count: number): Slots => ({
  count, start: new Float64Array(count), size: new Float64Array(count), grows: new Uint8Array(count).fill(1),
  shift: new Float64Array(count), scale: new Float64Array(count).fill(1), before: 0, after: 0,
});

/**
 * @param at pointer along the dock
 * @param amount 0..1, animated when the pointer enters and leaves
 * @param max scale directly under the pointer
 * @param reach distance in px where the effect ends
 */
export function magnify(s: Slots, at: number, amount: number, max: number, reach: number): void {
  let total = 0;
  let anchor = 0;
  for (let i = 0; i < s.count; i++) {
    const [start, size] = [s.start[i]!, s.size[i]!];
    const distance = Math.abs(at - (start + size / 2));
    const wave = s.grows[i] && distance < reach ? Math.cos((distance / reach) * (Math.PI / 2)) ** 2 : 0;
    const scale = 1 + (max - 1) * amount * wave;
    const extra = size * (scale - 1);
    s.scale[i] = scale;
    s.shift[i] = total + extra / 2;
    // The part of the growth that lies before the pointer.
    anchor += extra * Math.min(1, Math.max(0, (at - start) / size));
    total += extra;
  }
  for (let i = 0; i < s.count; i++) s.shift[i]! -= anchor;
  s.before = anchor;
  s.after = total - anchor;
}

/** Largest possible growth to one side, so the window has room for it. */
export const maxGrowth = (slot: number, max: number, reach: number): number => Math.ceil(((max - 1) * (reach + slot)) / 2);
