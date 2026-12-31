// Colours and markings of every skin. Paths are in head space: centre 0,0, eyes near
// y = 3, nose near y = 12, the head reaches about 40 to each side and 32 up and down.
import type { Build } from './rig/builds';

/** A patch on the body: position along the back (0 hip, 1 neck) and across it (-1 back, 1 belly). */
export interface Patch { u: number; v: number; ru: number; rv: number; color: string; seed?: number }

export interface FaceMark {
  d: string;
  color: string;
  /** Width when the mark is a line instead of a shape. */
  line?: number;
  opacity?: number;
  /** Fades out towards the edge. */
  soft?: boolean;
}

export type Finish = 'fur' | 'bare' | 'ghost' | 'neon' | 'galaxy' | 'pixel';

export interface Coat {
  fur: string;
  finish?: Finish;
  belly?: string;
  /** Colour of the lower legs and how far up they reach, 1 = whole leg. */
  socks?: string;
  sockTo?: number;
  tail?: string;
  tip?: string;
  rings?: string;
  /** Outside of the ears, one colour or left and right. */
  ears?: string | readonly [string, string];
  inner: string;
  iris: readonly [light: string, dark: string];
  nose: string;
  /** Lids and mouth. Falls back to a dark shade of the fur. */
  line?: string;
  whisker?: string;
  /** Outline that keeps the animal readable on any background. */
  rim: string;
  stripes?: string;
  rosettes?: readonly [ring: string, core: string];
  patches?: readonly Patch[];
  /** Behind the eyes, moves with the face. */
  face?: readonly FaceMark[];
  /** On the forehead, moves less than the face. */
  crown?: readonly FaceMark[];
  ruff?: string;
  /** Long hair at chest, cheeks and tail, 0..1. */
  fluff?: number;
  build?: Partial<Build>;
}

const MUZZLE = 'M0 7C7 6 14 10 14 17C14 25 6 29 0 29C-6 29 -14 25 -14 17C-14 10 -7 6 0 7Z';
const BLAZE = 'M0 -17C2 -8 3 0 8 5C17 9 19 21 11 33H-11C-19 21 -17 9 -8 5C-3 0 -2 -8 0 -17Z';
const TABBY_M = 'M-10.5 -31C-11 -23 -9 -17 -6.5 -12M0 -32V-17M10.5 -31C11 -23 9 -17 6.5 -12';
const TABBY_CHEEKS = 'M-41 3C-35 3 -30 5 -27 8M-40 13C-35 12 -31 13 -28 15M41 3C35 3 30 5 27 8M40 13C35 12 31 13 28 15';

const star = (x: number, y: number, r: number): string => `M${x} ${y - r}L${x + r * 0.28} ${y - r * 0.28}L${x + r} ${y}L${x + r * 0.28} ${y + r * 0.28}L${x} ${y + r}L${x - r * 0.28} ${y + r * 0.28}L${x - r} ${y}L${x - r * 0.28} ${y - r * 0.28}Z`;
const STARS = star(-3, -20, 4.6) + star(11, -25, 2.2) + star(-17, -23, 1.9) + star(26, -13, 1.7) + star(-28, -9, 2.4) + star(-33, 10, 1.6) + star(-23, 21, 2) + star(28, 17, 1.8) + star(5, -13, 1.4);

const tabby = (color: string): Pick<Coat, 'stripes' | 'rings' | 'crown' | 'face'> => ({
  stripes: color, rings: color,
  crown: [{ d: TABBY_M, color, line: 4 }],
  face: [{ d: TABBY_CHEEKS, color, line: 3 }],
});

const LONG_HAIR: Partial<Build> = {
  girth: 1.08,
  tail: { len: 86, r: [9, 11.5, 14.5, 16.5, 16, 12, 4] },
};
/** Flat face, small ears set wide apart. */
const PERSIAN: Partial<Build> = {
  ...LONG_HAIR,
  girth: 1.12,
  head: [0, -30.5, 19, -29, 35.5, -17.5, 43, 3, 39, 18.5, 24, 28.5, 0, 31],
  headW: 42,
  ear: {
    x: 27, y: -18, lean: 26, fold: 52,
    path: 'M-13 8C-12 -4 -7 -14 -1.5 -19C0 -20.6 2.6 -20.4 3.8 -18.4C8 -11 12 -2 12.5 8Z',
    inner: 'M-7 7C-6 -2 -3 -8.5 0.4 -12.2C1.2 -13 2.2 -12.8 2.8 -11.8C5.6 -7 8 -1 8.6 7Z',
  },
  eye: { x: 18, y: 4, rx: 9.2, ry: 9.6, slant: 2, almond: 0, pupil: 1 },
  nose: { y: 10.5, scale: 0.95 },
};
/** Slender with a wedge head, large ears and slanted eyes. */
const ORIENTAL: Partial<Build> = {
  girth: 0.92,
  head: [0, -32, 16, -30, 31.5, -18, 38, 1, 33, 16, 18.5, 29, 0, 33],
  headW: 38,
  eye: { x: 16.5, y: 2, rx: 8.4, ry: 8.6, slant: 13, almond: 0.75, pupil: 0.95 },
  tail: { len: 90, r: [7, 6.4, 6.2, 6, 5.8, 5.4, 4.4] },
};
const BARE: Partial<Build> = {
  girth: 0.92,
  ear: {
    x: 24, y: -18, lean: 27, fold: 50,
    path: 'M-17.5 8C-17.5 -10 -10 -25 -2.5 -34C-0.8 -36 2.4 -35.8 3.8 -33C10 -21 16 -6 17 8Z',
    inner: 'M-12 7C-12 -7 -6 -19 -0.4 -26.5C0.6 -28 2 -27.8 2.8 -26C7.8 -16 12 -4 12.6 7Z',
  },
  eye: { x: 17, y: 2, rx: 9, ry: 9.6, slant: 11, almond: 0.55, pupil: 1 },
  tail: { len: 86, r: [7, 5.6, 5, 4.7, 4.4, 4, 3.2] },
};

export const coats = {
  midnight: { fur: '#2f3142', inner: '#7a5a68', iris: ['#ffe58a', '#e9a02e'], nose: '#a4707e', line: '#0c0d14', whisker: '#c9cde4', rim: '#9aa0c4' },
  snow: { fur: '#eef0f6', inner: '#f3bcc2', iris: ['#a8dcff', '#4a90d9'], nose: '#eb97a2', line: '#4b4a66', rim: '#8f95b3' },
  ginger: {
    fur: '#eb9a4b', belly: '#fbe3c4', inner: '#f2b3a2', iris: ['#d6ec86', '#7fae3c'], nose: '#d9776e', line: '#5a2a1c', rim: '#7d4526',
    ...tabby('#c9702b'), face: [{ d: MUZZLE, color: '#fbe9d2' }, { d: TABBY_CHEEKS, color: '#c9702b', line: 3 }],
  },
  tuxedo: {
    fur: '#2b2c38', belly: '#f6f5f2', socks: '#f6f5f2', sockTo: 0.3, inner: '#8a6470', iris: ['#c9f08c', '#6fb14a'], nose: '#e292a0', line: '#0c0d14',
    whisker: '#ffffff', rim: '#9aa0c4', ruff: '#f6f5f2', face: [{ d: BLAZE, color: '#f6f5f2' }],
  },
  calico: {
    fur: '#fbf6ee', tail: '#33303a', tip: '#e08b3e', ears: ['#33303a', '#e08b3e'], inner: '#f0b8b4', iris: ['#e6d46a', '#a98a2c'], nose: '#e58f92', line: '#46343c', rim: '#8a7c86',
    patches: [
      { u: 0.02, v: -0.5, ru: 0.24, rv: 0.75, color: '#33303a', seed: 1 }, { u: 0.36, v: -0.75, ru: 0.17, rv: 0.6, color: '#e08b3e', seed: 2 },
      { u: 0.68, v: -0.2, ru: 0.12, rv: 0.5, color: '#33303a', seed: 3 },
    ],
    crown: [{ d: 'M-46 -40H-3C-1 -26 -5 -13 -12 -8C-20 -4 -26 4 -32 14L-48 12Z', color: '#33303a' }, { d: 'M46 -40H6C5 -28 8 -18 16 -13C25 -9 30 -4 34 4L48 2Z', color: '#e08b3e' }],
  },
  siamese: {
    fur: '#efe3d0', belly: '#f8f0e3', socks: '#5f483f', sockTo: 0.5, tail: '#5f483f', ears: '#54403a', inner: '#9a7a70', iris: ['#a9e0ff', '#3f8fe0'], nose: '#3d2e2b', line: '#2e211f', rim: '#7f6a5e', build: ORIENTAL,
    face: [{ d: 'M0 -21C18 -20 33 -8 33 9C33 27 18 37 0 37C-18 37 -33 27 -33 9C-33 -8 -18 -20 0 -21Z', color: '#5f483f', soft: true }],
  },
  greyTabby: {
    fur: '#9b9fa8', belly: '#dcdde0', inner: '#d9a9a6', iris: ['#d8ea8a', '#7ea13f'], nose: '#c98180', line: '#2c2d36', rim: '#565a68',
    ...tabby('#5b5f6b'), face: [{ d: MUZZLE, color: '#e6e6e8' }, { d: TABBY_CHEEKS, color: '#5b5f6b', line: 3 }],
  },
  russianBlue: { fur: '#7f8ea6', inner: '#c3a3b4', iris: ['#b6f2a0', '#3ea55f'], nose: '#6f6f8a', line: '#262b3b', rim: '#4c5870', build: { girth: 0.95 } },
  sphynx: {
    fur: '#e9bfae', finish: 'bare', belly: '#f3d3c5', inner: '#e59b93', iris: ['#c5eaf5', '#58a6bf'], nose: '#cf7f7d', line: '#6b3a3c', rim: '#9a6660', build: BARE,
    crown: [{ d: 'M-12 -21Q0 -26 12 -21M-10 -15.5Q0 -20 10 -15.5M-7 -10.5Q0 -14 7 -10.5', color: '#c48a7c', line: 1.7, opacity: 0.8 }],
  },
  bengal: {
    fur: '#dba258', belly: '#f6e2bd', inner: '#e7b293', iris: ['#c9efaa', '#5b9f57'], nose: '#c5705a', line: '#3b2015', rim: '#7a4e25', rosettes: ['#5e3a1e', '#c07a34'], rings: '#5e3a1e',
    crown: [{ d: TABBY_M, color: '#5e3a1e', line: 3.4 }], face: [{ d: MUZZLE, color: '#f9ead0' }, { d: TABBY_CHEEKS, color: '#5e3a1e', line: 2.6 }],
  },
  maine: {
    fur: '#8a6a4f', belly: '#cdb398', ruff: '#dcc7ae', fluff: 1, inner: '#d2a593', iris: ['#f2df84', '#b98b2b'], nose: '#b96f63', line: '#2d1d15', rim: '#4c3828',
    build: {
      ...LONG_HAIR,
      ear: {
        x: 23, y: -21, lean: 15, fold: 62,
        path: 'M-15.5 8C-14.5 -8 -9 -21 -3 -29L-1.5 -36L1.5 -30.5C3 -29.5 3.6 -28.6 4.2 -27.4C9 -17 13.5 -5 15 8Z',
        inner: 'M-8.5 7C-7.5 -4 -3.5 -14 0.2 -20.5C1 -21.5 2.1 -21.3 2.7 -20.2C6 -12 9.3 -3 10.3 7Z',
      },
    },
    ...tabby('#4d3727'), face: [{ d: MUZZLE, color: '#e3d0ba' }, { d: TABBY_CHEEKS, color: '#4d3727', line: 3 }],
  },
  cream: { fur: '#f2dab6', belly: '#fdf3e2', ruff: '#fdf3e2', fluff: 0.7, inner: '#f0b9a6', iris: ['#ffd98a', '#d98a2c'], nose: '#e2958a', line: '#6a4535', rim: '#a98663', build: PERSIAN, face: [{ d: MUZZLE, color: '#fdf3e2' }] },
  tortoise: {
    fur: '#3a2f33', tip: '#c26a2e', ears: ['#c26a2e', '#3a2f33'], inner: '#a5736d', iris: ['#ffd36a', '#d3862a'], nose: '#6e4a4c', line: '#150e11', whisker: '#e2d6d2', rim: '#a58c88',
    patches: [
      { u: 0.02, v: -0.2, ru: 0.1, rv: 0.45, color: '#c26a2e', seed: 4 }, { u: 0.2, v: -0.9, ru: 0.1, rv: 0.4, color: '#d9974f', seed: 5 }, { u: 0.36, v: 0.1, ru: 0.13, rv: 0.4, color: '#c26a2e', seed: 6 },
      { u: 0.55, v: -0.7, ru: 0.11, rv: 0.45, color: '#c26a2e', seed: 7 }, { u: 0.75, v: 0.3, ru: 0.09, rv: 0.5, color: '#d9974f', seed: 8 },
    ],
    crown: [{ d: 'M4 -44C1 -34 5 -28 1 -20C-2 -14 2 -6 -2 4C-9 4 -9 -7 -18 -8C-26 -9 -30 -2 -46 -4V-44Z', color: '#c26a2e' }], face: [{ d: 'M1 7C10 4 21 11 27 20C24 30 14 37 4 36C-2 32 3 25 0 20C-2 15 3 11 1 7Z', color: '#d9974f' }],
  },
  lilac: { fur: '#c9b8cf', belly: '#e6dcea', inner: '#eab9c6', iris: ['#ffd3a1', '#e08d4f'], nose: '#b98a9e', line: '#4b3b56', rim: '#83708d' },
  ghost: { fur: '#d5e4ff', finish: 'ghost', inner: '#b3c3ff', iris: ['#f4fdff', '#59c8ff'], nose: '#8fa4ea', line: '#40549a', rim: '#8db6ff' },
  neon: { fur: '#10131f', finish: 'neon', inner: '#ff4fd8', iris: ['#9dfcff', '#19d3ff'], nose: '#ff4fd8', line: '#38f2ff', whisker: '#38f2ff', rim: '#38f2ff' },
  galaxy: {
    fur: '#2c2360', finish: 'galaxy', inner: '#c06fd8', iris: ['#fff2b0', '#ff9fd0'], nose: '#ff9fd0', line: '#0f0b2b', whisker: '#e8dcff', rim: '#b79bff',
    crown: [{ d: 'M-30 24C-44 6 -36 -30 -8 -36C-22 -20 -10 -4 -30 24Z', color: '#ff7ac8', opacity: 0.28 }, { d: STARS, color: '#ffffff', opacity: 0.95 }],
  },
  pixel: { fur: '#f0a04b', finish: 'pixel', belly: '#ffe7c4', stripes: '#c8702a', rings: '#c8702a', inner: '#f7b5a0', iris: ['#2b1b2e', '#2b1b2e'], nose: '#d9606a', line: '#2b1b2e', rim: '#3a2233' },
  fox: {
    fur: '#e5813a', belly: '#fff4e6', ruff: '#fff4e6', fluff: 0.9, socks: '#3b2a2c', sockTo: 0.55, tip: '#fff4e6', ears: '#43302f', inner: '#f3dcc8', iris: ['#ffd77a', '#c9862b'], nose: '#2a1d20', line: '#3a1f18', rim: '#7a3d1d',
    face: [{ d: 'M0 9C8 3 14 7 22 6C32 4 38 2 48 -4V40H-48V-4C-38 2 -32 4 -22 6C-14 7 -8 3 0 9Z', color: '#fff4e6' }],
  },
  arcticFox: { fur: '#f1f5fb', ruff: '#ffffff', fluff: 1, inner: '#c9cfdf', iris: ['#ffd98f', '#c98d3a'], nose: '#2b2f3d', line: '#3c4258', rim: '#8b97b4' },
  shiba: {
    fur: '#e39a55', belly: '#fff3e2', ruff: '#fff3e2', fluff: 0.35, inner: '#f6d3b8', tip: '#fff3e2', socks: '#fff3e2', sockTo: 0.25, iris: ['#6b4229', '#3a2116'], nose: '#2c1d1c', line: '#3b2017', rim: '#80502a',
    face: [{ d: 'M0 7C7 2 13 8 20 9C29 9 36 5 48 0V40H-48V0C-36 5 -29 9 -20 9C-13 8 -7 2 0 7Z', color: '#fff3e2' }, { d: 'M-18 -11a4.2 3 -18 1 0 8 -2.6a4.2 3 -18 1 0 -8 2.6ZM18 -11a4.2 3 18 1 1 -8 -2.6a4.2 3 18 1 1 8 2.6Z', color: '#fff3e2' }],
  },
  rabbit: { fur: '#b79c86', belly: '#f3e8dc', tail: '#fbf5ee', tip: '#fbf5ee', fluff: 0.3, ruff: '#d9c6b4', inner: '#eebcb4', iris: ['#5a3b30', '#2d1b18'], nose: '#d98d8a', line: '#3b2723', rim: '#6f5748', face: [{ d: MUZZLE, color: '#f3e8dc' }] },
  redPanda: {
    fur: '#b9502c', belly: '#33231f', socks: '#33231f', sockTo: 0.6, rings: '#8a3318', ears: '#fbeee0', inner: '#5a2a1e', iris: ['#50301f', '#25140f'], nose: '#231715', line: '#2a1612', rim: '#6a2c16', fluff: 0.6,
    face: [
      { d: 'M0 6C8 5 15 10 15 17C15 26 7 31 0 31C-7 31 -15 26 -15 17C-15 10 -8 5 0 6Z', color: '#fdf1e4' }, { d: 'M-30 24C-41 18 -44 4 -36 -4C-30 0 -28 8 -29 14C-29 18 -26 21 -30 24ZM30 24C41 18 44 4 36 -4C30 0 28 8 29 14C29 18 26 21 30 24Z', color: '#fdf1e4' },
      { d: 'M-20 -12a5 3.4 -20 1 0 9 -3a5 3.4 -20 1 0 -9 3ZM20 -12a5 3.4 20 1 1 -9 -3a5 3.4 20 1 1 9 3Z', color: '#fdf1e4' }, { d: 'M-22 11C-23 18 -21 24 -17 30L-25 32C-28 25 -28 18 -26 12ZM22 11C23 18 21 24 17 30L25 32C28 25 28 18 26 12Z', color: '#8a3318' },
    ],
  },
} satisfies Record<string, Coat>;
