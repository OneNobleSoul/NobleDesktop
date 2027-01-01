// Everything about a coat that does not change from frame to frame.
import type { Coat } from '../coats';
import { mix, tones, type Tones } from './colors';

export type Ramp = readonly (readonly [offset: number, color: string])[];

export interface Paint {
  fur: Tones;
  body: Ramp;
  head: Ramp;
  /** Colour of legs on the far side. */
  far: string;
  belly: string;
  socks: string;
  socksFar: string;
  tail: Ramp;
  ears: readonly [string, string];
  line: string;
  whisker: string;
  pupil: string;
  neon: boolean;
}

const ramp = (t: Tones): Ramp => [[0, t.top], [0.55, t.base], [1, t.low]];

export function paint(c: Coat): Paint {
  const fur = tones(c.fur);
  const tail = c.tail ? ramp(tones(c.tail)) : ramp(fur);
  const ears = typeof c.ears === 'string' ? ([c.ears, c.ears] as const) : (c.ears ?? ([fur.base, fur.base] as const));
  const plain: Paint = {
    fur, tail, ears,
    body: ramp(fur),
    head: [[0, fur.top], [1, mix(fur.base, fur.top, 0.25)]],
    far: fur.far,
    belly: c.belly ?? fur.top,
    socks: c.socks ?? fur.base,
    socksFar: tones(c.socks ?? c.fur).far,
    line: c.line ?? fur.line,
    whisker: c.whisker ?? fur.line,
    pupil: c.finish === 'neon' ? '#06202b' : c.finish === 'ghost' ? '#3f6fd8' : '#0d0b14',
    neon: c.finish === 'neon',
  };
  if (c.finish !== 'galaxy') return plain;
  const sky: Ramp = [[0, '#6a4bd0'], [0.4, '#4a2f9c'], [0.75, '#2c2470'], [1, '#1b1a4d']];
  return { ...plain, body: sky, tail: [[0, '#d06bc9'], [0.45, '#6a4bd0'], [1, '#2c2470']], head: [[0, '#7a59dc'], [0.6, '#4b329f'], [1, '#38277f']], far: '#1a1847', ears: ['#5a3fc0', '#5a3fc0'] };
}
