// Things to wear for the pixel cat: small pictures, one letter per cell.
import type { FaceWear, HeadWear, NeckWear } from '../../types';
import { INK } from '../rig/inks';

/** Colours one cell. */
export type Put = (col: number, row: number, ink: number) => void;
type Picture = readonly string[];

const LETTERS: Record<string, number> = { a: INK.cloth, b: INK.fold, w: INK.white, g: INK.gold, r: INK.red, n: INK.night, k: INK.dark, c: INK.coal, l: INK.leaf };

const HATS: Partial<Record<HeadWear, Picture>> = {
  party: ['...g...', '...a...', '..www..', '..aaa..', '.wwwww.', '.aaaaa.', 'aaaaaaa'],
  santa: ['....rrr..', '..rrrrrr.', '.rrrrrrr.', 'ww.rrrrr.', 'ww.rrrrr.', '.wwwwwww.'],
  witch: ['...nnn.....', '..n.nnn....', '....nnn....', '....nnnn...', '...aaaga...', '...nnnnn...', 'nnnnnnnnnnn'],
  crown: ['g..g..g', 'gg.g.gg', 'ggggggg', 'gagggag'],
  topHat: ['kkkkkkk', '.knkkk.', '.knkkk.', '.knkkk.', '.aaaaa.', 'kkkkkkk'],
  beanie: ['...www...', '...www...', '..aabaa..', '.abaabaa.', '.abaabaa.', 'bbbbbbbbb'],
  headset: ['...bbbbbbbbb...', '.bb.........bb.', '.b...........b.', '.b...........b.', 'aa...........aa', 'aw...........wa', 'aa...........aa', 'aa...........aa'],
  flower: ['aa.aa......', 'aabaa......', '.bgb.......', 'aabaal.....', 'aa.aall....', '...........'],
  beret: ['......b....', '..aaaaaaa..', '.awwaaaaaaa', 'aaaaaaaaaaa', 'abbbbbbbaaa', '.kkkkkkk.bb'],
  propeller: ['.ggg.rrr.', '....g....', '..agrga..', '.aggrgga.', '.aggrgga.', 'aaaaaaaaa', '.bbbbbbb.'],
  pirate: ['.....ggg.....', '...ggcccgg...', '..gccwcwccg..', '.gcccwwwcccg.', 'gcccccccccccg', 'b.aawaaawaa..', 'bb...........'],
  graduate: ['.....ccc.....', '..ccccccccc..', 'cccccgggggccc', '..cccccccccg.', '...kkkkkkk.g.', '...aaaaaaa.g.'],
};

function stamp(picture: Picture, col: number, row: number, put: Put): void {
  picture.forEach((line, y) => {
    for (let x = 0; x < line.length; x++) {
      const ink = LETTERS[line[x]!];
      if (ink) put(col + x, row + y, ink);
    }
  });
}

/** `col`, `row`: the cell in the middle of the forehead edge. */
export function pixelHat(kind: HeadWear, col: number, row: number, put: Put): void {
  const picture = HATS[kind];
  // A headset goes down to the ears, everything else stands on the forehead.
  if (picture) stamp(picture, col - (picture[0]!.length >> 1), kind === 'headset' ? row - 1 : row - picture.length + 1, put);
}

const RING: Picture = ['.kkk.', 'kwwwk', 'kwkwk', 'kwkwk', '.kkk.'];
/** Closed eyes keep showing through. */
const SHUT: Picture = ['.kkk.', 'k...k', 'k...k', 'k...k', '.kkk.'];
const MONOCLE: Picture = ['.ggg.', 'gwwwg', 'gwkwg', 'gwkwg', '.ggg.'];
const MONOCLE_SHUT: Picture = ['.ggg.', 'g...g', 'g...g', 'g...g', '.ggg.'];
const SHADE: Picture = ['kkkkk', 'kwkkk', 'kkkkk', '.kkk.'];
const HEART: Picture = ['aa.aa', 'awkka', 'aakka', '.aaa.', '..a..'];
const HEART_SHUT: Picture = ['aa.aa', 'awaaa', 'akkka', '.aaa.', '..a..'];

/** `eyes`: middle cells of both eyes, left one first. */
export function pixelGlasses(kind: FaceWear, eyes: readonly (readonly [number, number])[], open: boolean, put: Put): void {
  const [left, right] = eyes;
  if (!left || !right || kind === 'none') return;
  if (kind === 'monocle') {
    stamp(open ? MONOCLE : MONOCLE_SHUT, left[0] - 3, left[1] - 2, put);
    put(left[0] - 3, left[1] + 3, INK.gold);
    put(left[0] - 4, left[1] + 4, INK.gold);
    return;
  }
  const lens = kind === 'hearts' ? (open ? HEART : HEART_SHUT) : kind === 'sunglasses' ? SHADE : open ? RING : SHUT;
  const top = kind === 'sunglasses' ? 1 : 2;
  stamp(lens, left[0] - 3, left[1] - top, put);
  stamp(lens, right[0] - 2, right[1] - top, put);
  if (kind !== 'hearts') for (let x = left[0] + 2; x < right[0] - 2; x++) put(x, Math.round((left[1] + right[1]) / 2) - 1, INK.dark);
}

const BOW: Picture = ['aa...aa', 'aaabaaa', 'aaabaaa', 'bb...bb'];
const BELL: Picture = ['gw', 'gg'];
const MEDAL: Picture = ['rw.wr', '.rwr.', '.ggg.', '.gwg.', '.ggg.'];
const ENDS: Picture = ['aaa', 'aaa', 'www', 'bbb'];
/** Curled up, the neck only shows behind the cheek. In the space of the head. */
const NAPE = [[-31, -27], [-37, -23], [-41, -17], [-44, -11], [-45, -5], [-45, 1], [-44, 7], [-41, 13]] as const;

export function pixelNape(kind: NeckWear, cell: (x: number, y: number) => readonly [number, number], put: Put): void {
  for (const [x, y] of NAPE) {
    if (kind === 'scarf' || kind === 'bandana') put(...cell(x - 6, y), INK.fold);
    put(...cell(x, y), INK.cloth);
  }
}

/** `cell` turns a place in the space of the neck into column and row, see anchors.ts. What hangs from the neck goes to `hung`. */
export function pixelNeck(kind: NeckWear, throat: number, cell: (x: number, y: number) => readonly [number, number], put: Put, hung: Put): void {
  const sag = (x: number) => 3 - (x * x) / 62;
  // The scarf is one thick piece, so it gets a contour as a whole.
  const around = kind === 'scarf' ? hung : put;
  for (let x = -20; x <= 20; x += 2) {
    const ink = kind === 'scarf' && x % 8 === 0 ? INK.fold : INK.cloth;
    around(...cell(x, sag(x)), ink);
    if (kind === 'scarf' || kind === 'bandana') around(...cell(x, sag(x) + 5), ink);
  }
  if (kind === 'bandana') {
    for (let y = 6; y <= 24; y += 2) {
      const half = 18 * (1 - y / 26);
      for (let x = -half; x <= half; x += 2) put(...cell((throat * y) / 24 + x, y), INK.cloth);
    }
    for (const [x, y] of [[-9, 7], [6, 7], [-1, 15]] as const) put(...cell((throat * y) / 24 + x, y), INK.white);
    return;
  }
  const [col, row] = cell(throat, sag(throat));
  if (kind === 'collar') stamp(BELL, col - 1, row + 1, hung);
  else if (kind === 'medal') stamp(MEDAL, col - 2, row, hung);
  else if (kind === 'bow') stamp(BOW, col - 3, row, hung);
  else if (kind === 'scarf') stamp(ENDS, col - 1, row + 2, hung);
}
