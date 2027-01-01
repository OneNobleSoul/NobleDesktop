// Drawings of the treats as layers from back to front. 200 units are the height of the
// animal, the centre is 0,0 and the lowest point lies at 18.
import type { TreatKind } from './treat';

export interface Layer {
  d: string;
  /** Filled with a ramp of this colour, light from above. */
  ramp?: string;
  fill?: string;
  /** Drawn as a line of this colour. */
  line?: string;
  width?: number;
  opacity?: number;
}

export interface TreatArt {
  /** Everything that belongs to the treat, for the contour. */
  shape: string;
  contour: string;
  /** Left and right end. */
  ends: readonly [number, number];
  /** The part that shows its inside in this colour where it is bitten off. */
  flesh: string;
  inside: string;
  layers: Layer[];
}

const circle = (x: number, y: number, r: number): string => `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;

const FISH = {
  body: 'M-37 4C-33 -8 -17 -14.5 -1 -13C10 -12 18 -6 24 -1C28 -8 33 -13 38.5 -14C36 -5 36 7 39 16C33 15 28 11 24 5.5C17 12 6 18 -9 18C-24 18 -33 12 -37 4Z',
  fin: 'M-12 -11C-9 -20 5 -22 13 -19C10 -16 10 -11 12 -7Z',
};

const BERRY = 'M-9 -11C0 -11.5 7 -5 7.5 3C8 11 1 18 -8.5 18C-18 18 -25 11.5 -25 3.5C-25 -5 -18 -10.5 -9 -11Z';
const SMALL_BERRY = 'M18 -3.5C25 -3.5 30 1 30 7C30 13.5 25.5 18 18.5 18C11.5 18 7 13.5 7 7.5C7 1.5 11.5 -3.5 18 -3.5Z';
const SEPALS = 'M-9 -8C-15 -6 -20 -7.5 -23 -11C-18 -14 -13 -13.5 -9.5 -11C-11 -15 -9 -18.5 -6 -20.5C-3.5 -17 -4 -13.5 -6.5 -11C-3 -14 2 -14.5 6 -12.5C4 -8.5 -2 -6.5 -9 -8Z';
const SMALL_SEPALS = 'M17.5 -2C13.5 -1.5 11 -3 9.5 -5.5C12.5 -7 15 -6.5 17.5 -4.5C18 -7.5 20 -9.5 23 -10C23.5 -7.5 22.5 -5.5 20.5 -4C23 -4.5 26 -4 27.5 -2C25 0 21 0 17.5 -2Z';
/** Drupelets in rows, the front ones last. */
const DRUPELETS: readonly (readonly [number, number, number])[] = [
  [-17.5, -4.5, 6], [-0.5, -4.5, 6], [-9, -6, 6.4], [-20, 3.5, 5.6], [2.5, 3.5, 5.6], [-13.5, 2, 6.4], [-4, 2.5, 6.4], [-17, 11, 5.8], [-0.5, 11, 5.8], [-8.5, 11.5, 6.4],
  [13, 1.5, 4.5], [23.5, 1.5, 4.5], [18, 0.5, 4.7], [11.5, 8, 4.4], [25.5, 8, 4.4], [18.5, 7.5, 5], [14.5, 13.5, 4.4], [22.5, 13.5, 4.4],
];

const BONE = 'M-23 -6.5C-24 -15 -37 -15.5 -38 -6C-38.4 -1.5 -36 1 -34 2C-37 4 -39 7.5 -37.5 11.5C-35 19.5 -24 20 -22 11C-10 8.5 10 8.5 22 11C24 20 35 19.5 37.5 11.5C39 7.5 37 4 34 2C36 1 38.4 -1.5 38 -6C37 -15.5 24 -15 23 -6.5C10 -4 -10 -4 -23 -6.5Z';

const CARROT = {
  root: 'M-15 -10.5C-5 -13.5 12 -8 27 2C33 6 38.5 11 38.5 14C38 17 31 17.5 24 17.5C10 18 -7 18.5 -15 15C-22 11.5 -22 -7.5 -15 -10.5Z',
  leaves: 'M-17 5C-24 9 -34 13 -40 10C-40 5 -34 2 -29 2C-33 0 -39 0 -42 -4C-40 -8 -34 -8 -29 -5C-31 -8 -35 -12 -33 -18C-26 -15 -22 -6 -17 2Z',
};

const BAMBOO = {
  stem: 'M-35 3C-35 0.5 -33 0 -30 0H-14C-12.5 -1 -10.5 -1 -9 0H12C13.5 -1 15.5 -1 17 0H31C34.5 0 35.5 1 35.5 4V14C35.5 17 34 18 31 18H17C15.5 19 13.5 19 12 18H-9C-10.5 19 -12.5 19 -14 18H-30C-33 18 -35 17.5 -35 14Z',
  leaves: 'M14 1C8 -8 -3 -14 -17 -15C-13 -7 -2 1 14 1ZM14 1C9 -8 12 -17 22 -21.5C26.5 -13 24 -4 14 1ZM14 1C20 -6 29 -9 40 -7C36 0 26 4 14 1Z',
};

export const TREAT_ART: Record<TreatKind, TreatArt> = {
  fish: {
    shape: FISH.fin + FISH.body, contour: '#33506f', ends: [-37, 39], flesh: FISH.body, inside: '#f4b8a4',
    layers: [
      { d: FISH.fin, ramp: '#5585b0' },
      { d: FISH.body, ramp: '#78aed2' },
      { d: 'M-37 4C-22 9 2 9 22 4C16 12 6 18.5 -9 18.5C-24 18 -33 12 -37 4Z', fill: '#eaf3f5', opacity: 0.9 },
      { d: 'M-4 -6Q-0.5 -2 -4 2M5 -6Q8.5 -2 5 2M13 -4.5Q16 -1.5 13 1.5M30 -5Q31.5 1 31 8', line: '#47759f', width: 1.8, opacity: 0.6 },
      { d: 'M-16 -10Q-11 -2 -14 7', line: '#47759f', width: 2, opacity: 0.7 },
      { d: circle(-25, -1, 4), fill: '#14202e' },
      { d: circle(-26.2, -2.4, 1.5), fill: '#fff' },
      { d: 'M-36 6Q-32 8.5 -28.5 7.5', line: '#33506f', width: 1.6, opacity: 0.8 },
    ],
  },
  blackberry: {
    shape: SMALL_BERRY + BERRY + SMALL_SEPALS + SEPALS, contour: '#3a2150', ends: [-25, 30], flesh: SMALL_BERRY + BERRY, inside: '#c04f86',
    layers: [
      { d: SMALL_BERRY + BERRY, fill: '#3b1f50' },
      ...DRUPELETS.flatMap(([x, y, r]): Layer[] => [
        { d: circle(x, y, r), ramp: '#6b3f8c', line: '#351b49', width: 1.1 },
        { d: `M${x - r * 0.5} ${y - r * 0.15}Q${x - r * 0.4} ${y - r * 0.55} ${x + r * 0.05} ${y - r * 0.6}`, line: '#fff', width: r * 0.24, opacity: 0.42 },
      ]),
      { d: SMALL_SEPALS + SEPALS, ramp: '#6ea651' },
    ],
  },
  bone: {
    shape: BONE, contour: '#6f5748', ends: [-38, 38], flesh: BONE, inside: '#d08f74',
    layers: [
      { d: BONE, ramp: '#f2e4cb' },
      { d: 'M-20 8.5C-9 6 9 6 20 8.5C23 12 23 17 27 18.5L-27 18.5C-23 17 -23 12 -20 8.5Z', fill: '#c9ad8a', opacity: 0.45 },
      { d: 'M-19 -2.5C-8 -0.5 8 -0.5 19 -2.5', line: '#fff', width: 2.6, opacity: 0.75 },
      { d: 'M-33 -7Q-31.5 -10.5 -28.5 -10.5M29 -10.5Q32 -10.5 33 -7.5', line: '#fff', width: 2.6, opacity: 0.8 },
    ],
  },
  carrot: {
    shape: CARROT.leaves + CARROT.root, contour: '#74381a', ends: [-42, 38], flesh: CARROT.root, inside: '#ffc27a',
    layers: [
      { d: CARROT.leaves, ramp: '#6faa4e' },
      { d: 'M-19 3C-24 -3 -28 -9 -32 -14M-19 3C-26 -1 -33 -3 -38 -4M-19 4C-26 4 -32 6 -37 9', line: '#3f6f35', width: 1.5, opacity: 0.6 },
      { d: CARROT.root, ramp: '#f08b3a' },
      { d: 'M-8 -11.5Q-5.5 -7.5 -7 -3.5M3 -9Q5 -6 4 -3M0 17.5Q-1.5 13.5 0 10.5M14 17.5Q12.5 14.5 14 12M17 -3.5Q18.5 -1 17.5 1.5', line: '#b3541c', width: 2, opacity: 0.65 },
      { d: 'M-14 -6.5C-4 -9 8 -4.5 20 2', line: '#fff', width: 2.6, opacity: 0.4 },
    ],
  },
  bamboo: {
    shape: BAMBOO.leaves + BAMBOO.stem, contour: '#35512c', ends: [-35, 38], flesh: BAMBOO.stem, inside: '#e9efc2',
    layers: [
      { d: BAMBOO.stem, ramp: '#93c060' },
      { d: 'M-30 4H-15M-8 4H11M18 4H30', line: '#fff', width: 2.8, opacity: 0.42 },
      { d: 'M-11.5 -0.5V18.5M14.5 -0.5V18.5', line: '#4d7a36', width: 2.4, opacity: 0.75 },
      { d: BAMBOO.leaves, ramp: '#5f9a4b' },
      { d: 'M12 0C4 -7 -5 -11 -14 -13M14.5 -1C14 -9 16.5 -15 21 -19M16 0C23 -4 30 -6 37 -6', line: '#2f5d30', width: 1.5, opacity: 0.55 },
    ],
  },
};

/** A treat is gone after this many bites. */
const BITES = 5;
/** Depth of the teeth marks next to each other, so the edge is not a straight line. */
const TEETH = [1.5, -1.5, 2, -0.5, 1, -2] as const;
const TOOTH = 13.5;

/** Eating goes on all the time, but the drawing gets smaller bite by bite. */
export const bitesOf = (eaten: number): number => Math.ceil(Math.min(1, eaten) * BITES);

/** Where the treat ends on the bitten side. Seen from there, so the left side is mirrored. */
export function bittenAt(art: TreatArt, bites: number, side: -1 | 1): number {
  const [left, right] = art.ends;
  return (side > 0 ? right : -left) - ((right - left) * bites * 0.85) / BITES;
}

/** The bitten edge at `x` as a line from top to bottom, when the right side is eaten. */
export function biteEdge(x: number, bites: number): string {
  let d = `M${x} -40`;
  for (let i = 0; i < 4; i++) {
    const depth = TEETH[(i + bites) % TEETH.length]!;
    d += `L${x + depth} ${i * TOOTH - 30}A7.8 7.8 0 0 0 ${x + depth * 0.4} ${(i + 1) * TOOTH - 30}`;
  }
  return `${d}V40`;
}
