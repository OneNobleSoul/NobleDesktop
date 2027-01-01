// Body plans. One rig drives all species, a plan gives it proportions.
import type { Pose, SkinDef, Species } from '../skins';
import type { Rig } from './rig';

export interface EarPlan {
  /** Base point of the right ear, mirrored for the left. */
  x: number; y: number;
  /** Outward lean in degrees. */
  lean: number;
  /** Outline and inside, base at 0,0, tip up, outer edge at +x. */
  path: string;
  inner: string;
  /** How far the ear turns when it goes flat, in degrees. */
  fold: number;
  /** Long ears swing back together instead of to the sides. */
  sweep?: boolean;
}

export interface Build {
  /** Right half of the head from crown to chin as x, y pairs. */
  head: readonly number[];
  headW: number; headH: number;
  ear: EarPlan;
  eye: { x: number; y: number; rx: number; ry: number; slant: number; almond: number; pupil: number };
  /** Protruding muzzle. `len` is how far it reaches past the face at full turn, 0 for none. */
  snout: { y: number; len: number; r0: number; r1: number };
  nose: { y: number; scale: number };
  tail: { len: number; r: readonly number[] };
  /** Where the tail starts on the rump, in hip radii: behind the hip and above it. */
  rump: readonly [back: number, up: number];
  /** The tail lies on the back and is drawn over the body. */
  tailOnBack?: boolean;
  /** Both hind legs push at once. */
  hops?: boolean;
  /** Radii: shoulder, elbow, ankle, paw. */
  arm: readonly [number, number, number, number];
  /** Radii: knee, hock, ball, toe. */
  leg: readonly [number, number, number, number];
  /** Factor for the thickness of the body. */
  girth: number;
  whiskers: number;
  /** Applies to all poses in which the tail does not lie around the body. */
  carry?: Partial<Rig>;
  poses?: Partial<Record<Pose, Partial<Rig>>>;
}

const CAT: Build = {
  head: [0, -34, 17, -30.8, 32.5, -19, 40, 2, 36, 17.5, 22, 28.5, 0, 31.5],
  headW: 40, headH: 31.5,
  ear: {
    x: 23.5, y: -21.5, lean: 19, fold: 62,
    path: 'M-15.5 8C-14 -7 -8 -20 -2 -27C-0.4 -29 2.6 -28.8 3.9 -26.4C8.5 -17 13.5 -5 15 8Z',
    inner: 'M-8.5 7C-7.5 -4 -3.5 -14 0.2 -19.5C1 -20.5 2.1 -20.3 2.7 -19.2C6 -12 9.3 -3 10.3 7Z',
  },
  eye: { x: 17, y: 3, rx: 8.8, ry: 9.8, slant: 7, almond: 0.25, pupil: 1 },
  snout: { y: 15, len: 0, r0: 0, r1: 0 },
  nose: { y: 13, scale: 1 },
  tail: { len: 84, r: [8.5, 7.8, 7.5, 7.4, 7.2, 6.8, 5.6] },
  rump: [0.7, 0.15],
  arm: [13.5, 10.5, 8.4, 8],
  leg: [14, 9, 7.8, 7.6],
  girth: 1, whiskers: 1,
};

const FOX: Build = {
  ...CAT,
  head: [0, -29, 16, -27.5, 31, -16, 41, 5, 38, 16, 22, 26, 0, 29],
  headW: 40, headH: 29,
  ear: {
    x: 21, y: -19, lean: 15, fold: 66,
    path: 'M-15 8C-14.5 -9 -9 -25 -2 -35C-0.5 -37 2.4 -36.8 3.6 -34.4C9 -22 13.5 -7 14.5 8Z',
    inner: 'M-8.5 7C-8 -5 -4.5 -18 0 -25.5C0.8 -26.8 2 -26.6 2.6 -25.2C6.4 -16 9.4 -5 10 7Z',
  },
  eye: { x: 16.5, y: 0.5, rx: 7, ry: 7.8, slant: 13, almond: 0.7, pupil: 1.12 },
  snout: { y: 13, len: 15, r0: 15, r1: 7 },
  nose: { y: 12, scale: 1.25 },
  tail: { len: 94, r: [7, 10, 14.5, 17.5, 17.5, 13, 3.5] },
  arm: [12.5, 9, 7, 7], leg: [13, 8, 7, 7],
  girth: 0.96, whiskers: 0.5,
  carry: { tailA: 178, tailB: -4, tailC: -9, tailWave: 0.7 },
  poses: {
    sit: { tailA: 186, tailB: -12, tailC: -22, tailWave: 0.5 },
    alert: { tailA: 172, tailB: -14, tailC: -8, tailWave: 0.5 },
    happy: { tailA: 176, tailB: -20, tailC: 4, tailWave: 1.6 },
    groom: { tailA: 186, tailB: -12, tailC: -22, tailWave: 0.4 },
    fall: { tailA: 128, tailB: -14, tailC: 16, tailWave: 2 },
    stretch: { tailA: 118, tailB: -4, tailC: 8, tailWave: 0.6 },
    eat: { tailA: 196, tailB: -16, tailC: -24, tailWave: 0.3 },
    roll: { headY: -45, tailA: 2, tailB: 10, tailC: 26 },
  },
};

const DOG: Build = {
  ...CAT,
  head: [0, -31, 17, -29.5, 33, -18, 42, 4, 39, 18, 23, 28.5, 0, 31],
  headW: 41, headH: 31,
  ear: {
    x: 23, y: -21, lean: 15, fold: 78,
    path: 'M-13 8C-12.5 -4 -8.5 -14 -2.5 -20.5C-0.8 -22.3 2.4 -22 3.7 -19.9C8.5 -12 12 -3 12.5 8Z',
    inner: 'M-7 7C-6.5 -2 -3.5 -9 0 -13C1 -14 2.2 -13.8 2.8 -12.7C5.8 -7.5 8 -1 8.4 7Z',
  },
  eye: { x: 16, y: 0, rx: 5.6, ry: 6.8, slant: 5, almond: 0.35, pupil: 1.5 },
  snout: { y: 13, len: 10, r0: 16, r1: 10 },
  nose: { y: 11, scale: 1.55 },
  tail: { len: 72, r: [8, 9.5, 11, 12, 11.5, 9.5, 4.5] },
  rump: [0.52, 0.72], tailOnBack: true,
  arm: [14, 10.5, 8.6, 8.4], leg: [14.5, 9, 8, 8],
  girth: 1.04, whiskers: 0,
  // The tail lies curled on the back.
  carry: { tailA: 118, tailB: -30, tailC: -66, tailWave: 0.5 },
  poses: {
    sit: { tailA: 150, tailB: -34, tailC: -62, tailWave: 0.5 }, alert: { tailA: 150, tailB: -34, tailC: -62, tailWave: 0.5 },
    groom: { tailA: 150, tailB: -34, tailC: -62, tailWave: 0.5 }, happy: { tailA: 150, tailB: -34, tailC: -62, tailWave: 1.7 },
    fall: { tailA: 110, tailB: -20, tailC: -36, tailWave: 1.6 },
    bat: { tailA: 150, tailB: -34, tailC: -62, tailWave: 1.2 }, yawn: { tailA: 150, tailB: -34, tailC: -62, tailWave: 0.5, mouth: 1.7, tongue: 1.7 },
    scratch: { tailA: 150, tailB: -34, tailC: -62, tailWave: 0.5 }, roll: { headY: -44 },
  },
};

const CROUCH: Partial<Rig> = {
  hipX: -20, hipY: -31, hipR: 31, midY: -4, midR: 30, chestX: 15, chestY: -38, chestR: 23.5,
  headX: 30, headY: -72, yaw: 0.35, fnX: 24, ffX: 34, hnX: 12, hfX: 20, foot: 90, haunch: 25,
};
const RABBIT: Build = {
  ...CAT,
  head: [0, -30, 15, -28.5, 28, -17, 35, 3, 33, 17, 20, 28, 0, 30.5],
  headW: 35, headH: 30,
  ear: {
    x: 12.5, y: -23, lean: 10, fold: 96, sweep: true,
    path: 'M-8.5 8C-12.5 -10 -13 -32 -7 -47C-4.5 -53 3 -53.5 6 -48C13 -34 12 -11 8 8Z',
    inner: 'M-4.5 4C-7.5 -10 -8 -30 -4 -41C-2.5 -45 1.2 -45 3 -41C7.5 -30 7 -10 4 4Z',
  },
  eye: { x: 17, y: 1, rx: 7, ry: 8.4, slant: 0, almond: 0, pupil: 1.5 },
  nose: { y: 10, scale: 0.85 },
  tail: { len: 16, r: [7, 10, 12, 12.5, 12, 10, 7] },
  hops: true,
  arm: [12, 8.6, 7, 6.8], leg: [15, 9, 8, 7.6],
  girth: 1.04, whiskers: 0.7,
  carry: { tailA: 158, tailB: 0, tailC: 0, tailWave: 0.4 },
  poses: {
    sit: CROUCH,
    walk: { hipY: -44, hipR: 26, chestY: -42, chestR: 22, headX: 47, headY: -77, midY: -4 },
    run: { hipY: -42, hipR: 25, chestY: -42, headX: 58, headY: -70, ears: -0.55 },
    jump: { headY: -92, ears: -0.4 },
    fall: { headY: -80, ears: 1 },
    alert: { hipX: -12, hipY: -28, hipR: 28, chestX: 4, chestY: -64, chestR: 21, headX: 12, headY: -96, fnX: 26, fnY: -44, ffX: 34, ffY: -47, wrist: 60, hnX: 14, foot: 90 },
    happy: { ...CROUCH, headRot: -6, yaw: 0.2 },
    groom: { ...CROUCH, chestY: -46, headX: 27, headY: -82, headRot: 10, fnX: 46, fnY: -48, wrist: -130 },
    loaf: { headY: -66, tailA: 170, tailB: 0, tailC: 0, ears: -0.8 },
    sleep: { tailA: 170, tailB: 0, tailC: 0, ears: -1, headY: -30 },
    hang: { headY: -118, chestY: -80, hipY: -46, fnY: -48, ffY: -56, tailA: 200, tailB: 0, tailC: 0, ears: -0.75 },
    stretch: { ears: -0.9 },
    roll: { headX: -40, headY: -44, headRot: -44, tailA: 20, tailB: 0, tailC: 0 },
    yawn: { ...CROUCH, headX: 27, headY: -78 },
    eat: { headY: -42 },
  },
};

const RED_PANDA: Build = {
  ...CAT,
  head: [0, -30.5, 19, -29, 35, -17, 42, 3, 38, 18.5, 23, 28.5, 0, 31],
  headW: 41, headH: 31,
  ear: {
    x: 27, y: -17, lean: 26, fold: 50,
    path: 'M-13 8C-15 -4 -11 -16 -2 -19C7 -20.5 14 -10 13 8Z',
    inner: 'M-7.5 6C-9 -3 -6 -11 -0.6 -12.6C5 -13.5 9 -6 8.4 6Z',
  },
  eye: { x: 16, y: 2, rx: 6, ry: 6.8, slant: 4, almond: 0.2, pupil: 1.5 },
  snout: { y: 16, len: 5, r0: 13, r1: 9.5 },
  nose: { y: 12, scale: 1.4 },
  tail: { len: 92, r: [9.5, 12, 14, 14.5, 14.5, 14, 10.5] },
  arm: [14.5, 11.5, 9.6, 9], leg: [15, 10.5, 9, 8.4],
  girth: 1.06, whiskers: 0.4,
  carry: { tailA: 172, tailB: -6, tailC: -10, tailWave: 0.7 },
  poses: {
    sit: { tailA: 186, tailB: -12, tailC: -22, tailWave: 0.5 },
    groom: { tailA: 186, tailB: -12, tailC: -22, tailWave: 0.5 },
    fall: { tailA: 120, tailB: -10, tailC: 16, tailWave: 2 },
    eat: { tailA: 196, tailB: -16, tailC: -24, tailWave: 0.3 },
    roll: { headY: -45, tailA: 2, tailB: 10, tailC: 26 },
    // Red pandas rise on their hind legs with both arms up when something is new.
    alert: { hipX: -10, hipY: -34, hipR: 28, chestX: 2, chestY: -74, headX: 8, headY: -120, fnX: 46, fnY: -70, ffX: 55, ffY: -80, wrist: -64, hnX: 8, hfX: 20, foot: 60, tailA: 190, tailB: -10, tailC: -14 },
  },
};

export const builds: Record<Species, Build> = { cat: CAT, fox: FOX, dog: DOG, rabbit: RABBIT, redPanda: RED_PANDA };

export const buildFor = (skin: SkinDef): Build => ({ ...builds[skin.species], ...skin.coat.build });
