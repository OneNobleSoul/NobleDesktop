import { describe, expect, it } from 'vitest';
import { arrange } from './arrange';
import { check, COLORS, draw, format, MAX_CODE, parse, read, readColor, write, writeColor, type Profile } from './crosshair';
import { PRESETS } from './presets';
import { sceneFor } from './scenes';

const profile = (code: string): Profile => parse(code)!;

const CODES = [
  '0',
  '0;P',
  '0;s;1',
  '0;P;c;5;h;0;0l;4;0o;2;0a;1;0f;0;1b;0',
  '0;s;1;P;c;5;h;0;m;1;0l;4;0o;2;0a;1;0f;0;1b;0;S;c;4;o;1',
  '0;P;c;1;o;1;d;1;z;3;f;0;0b;0;1b;0',
  '0;P;c;8;u;FF8000FF;h;0;b;1;f;0;s;0;0t;1;0l;3;0o;1;0a;1;0f;0;1b;0',
  '0;p;0;s;1;P;c;7;t;2;o;0.35;d;1;f;0;0t;4;0l;1;0o;2;0a;0.784;0f;0;1t;3;1l;2;1o;6;1a;0.1;1m;0;1f;0;A;c;5;h;0;0l;2;0o;2;0a;1;0f;0;1b;0;S;c;1;s;0.628;o;1',
  '0;P;h;0;0t;1;0l;3;0v;0;0g;1;0o;1;0a;1;0f;0;1b;0',
  '0;P;c;5;o;1;f;0;m;1;0t;10;0l;20;0o;20;0a;1;0m;1;0s;1.5;0e;0.25;1t;10;1l;10;1o;40;1a;1;1s;3;1e;0.1',
  '0;c;1;s;1;S;s;0.7;P;d;1',
  // Keys and sections from a later version, and explicit defaults
  '0;q;7;P;2l;4;xy;abc;c;0;0l;6;Z;a;1',
  // The second value counts
  '0;P;c;1;c;5',
];

describe('codes', () => {
  it.each(CODES)('come back unchanged: %s', (code) => expect(format(profile(code))).toBe(code));

  it.each([
    ['', 'start'], ['1;P;c;5', 'start'], ['P;c;5', 'start'], ['00;P', 'start'], ['hello', 'start'],
    ['0;P;c', 'pairs'], ['0;', 'pairs'], ['0;P;;c;5', 'pairs'], ['0;P;c;5;', 'pairs'], ['0;P;c;;h;0', 'pairs'], ['0;1;2;3', 'pairs'], ['0;hello;world', 'pairs'], ['0;P;0.5;c', 'pairs'],
    ['0;P;c;5 ', 'characters'], ['0;P;ä;5', 'characters'], ['<script>', 'characters'], ['https://example.org', 'characters'], ['0;P;c;5\n', 'characters'],
    [`0${';a;1'.repeat(MAX_CODE / 4)}`, 'long'],
  ] as const)('are refused: %j', (code, problem) => {
    expect(check(code)).toBe(problem);
    expect(parse(code)).toBeNull();
  });

  it('are read in pairs, also when a value looks like a key or a section', () => {
    const p = profile('0;P;u;P;0t;1;s;A;0l;0;A;0l;9');
    expect([read(p, '0t'), read(p, '0l'), p.length]).toEqual([1, 0, 3]);
  });
});

describe('values', () => {
  it('have the defaults of the game', () => {
    const p = profile('0;A;c;7;0l;1');
    expect([read(p, 'c'), read(p, 'h'), read(p, 'o'), read(p, 'd'), read(p, 'z')]).toEqual([0, 1, 0.5, 0, 2]);
    expect([read(p, '0t'), read(p, '0l'), read(p, '0o'), read(p, '0a')]).toEqual([2, 6, 3, 0.8]);
    expect([read(p, '1t'), read(p, '1l'), read(p, '1o'), read(p, '1a')]).toEqual([2, 2, 10, 0.35]);
  });

  it('stay within the limits of the game', () => {
    const p = profile('0;P;0l;9999;0o;-4;0a;7;0t;2.4;1l;abc;c;99');
    expect([read(p, '0l'), read(p, '0o'), read(p, '0a'), read(p, '0t'), read(p, '1l'), read(p, 'c')]).toEqual([20, 0, 1, 2, 2, 8]);
    expect(read(write(p, '0l', 50), '0l')).toBe(20);
  });

  it('change one at a time and leave the rest alone', () => {
    const code = '0;s;1;P;c;5;xy;1;0l;4;1b;0;A;0l;3;S;c;4';
    expect(format(write(profile(code), '0l', 9))).toBe('0;s;1;P;c;5;xy;1;0l;9;1b;0;A;0l;3;S;c;4');
    expect(format(write(profile(code), 'o', 0.35))).toBe('0;s;1;P;c;5;xy;1;o;0.35;0l;4;1b;0;A;0l;3;S;c;4');
    expect(format(write(profile(code), '1o', 12))).toBe('0;s;1;P;c;5;xy;1;0l;4;1b;0;1o;12;A;0l;3;S;c;4');
  });

  it('go away when they are the default', () => {
    expect(format(write(profile('0;P;c;5;0l;4'), '0l', 6))).toBe('0;P;c;5');
    expect(format(write(profile('0;P;c;1;c;5;0l;4'), 'c', 0))).toBe('0;P;0l;4');
  });

  it('get a section when there is none', () => {
    expect(format(write(profile('0;s;1;S;c;4'), 'd', 1))).toBe('0;s;1;P;d;1;S;c;4');
  });

  it('have no rounding errors', () => {
    expect(format(write(profile('0'), 'o', 0.1 + 0.2))).toBe('0;P;o;0.3');
  });
});

describe('colours', () => {
  it('are one of the game or an own one', () => {
    expect(readColor(profile('0'))).toEqual({ hex: '#ffffff', index: 0 });
    expect(readColor(profile('0;P;c;5'))).toEqual({ hex: COLORS[5], index: 5 });
    expect(readColor(profile('0;P;c;8;u;FF8000FF'))).toEqual({ hex: '#ff8000' });
    expect(readColor(profile('0;P;u;FF8000;b;1'))).toEqual({ hex: '#ff8000' });
    expect(readColor(profile('0;P;c;1;u;FF8000FF'))).toEqual({ hex: COLORS[1], index: 1 });
    expect(readColor(profile('0;P;c;8;u;nope'))).toEqual({ hex: '#ffffff' });
  });

  it('can be changed in both directions', () => {
    const own = writeColor(profile('0;P;c;5;h;0;0l;4'), '#12ab9f');
    expect(format(own)).toBe('0;P;c;8;u;12AB9FFF;h;0;b;1;0l;4');
    expect(readColor(own)).toEqual({ hex: '#12ab9f' });
    expect(format(writeColor(own, 7))).toBe('0;P;c;7;h;0;0l;4');
    expect(format(writeColor(own, 0))).toBe('0;P;h;0;0l;4');
  });
});

describe('the picture', () => {
  it('has four lines around the centre', () => {
    const { bars, outline, color, reach } = draw(profile('0;P;c;1;h;0;0l;4;0o;2;0a;1;1b;0'));
    expect(bars).toEqual([
      { x: 2, y: -1, w: 4, h: 2, opacity: 1 }, { x: -6, y: -1, w: 4, h: 2, opacity: 1 },
      { x: -1, y: 2, w: 2, h: 4, opacity: 1 }, { x: -1, y: -6, w: 2, h: 4, opacity: 1 },
    ]);
    expect([outline.width, color, reach]).toEqual([0, '#00ff00', 6]);
  });

  it('draws the outer lines below the inner ones and the dot on top', () => {
    const { bars, outline, reach } = draw(profile('0;P;d;1;z;3;a;0.9;t;2;o;1'));
    expect(bars).toHaveLength(9);
    expect(bars[0]).toEqual({ x: 10, y: -1, w: 2, h: 2, opacity: 0.35 });
    expect(bars.at(-1)).toEqual({ x: -1, y: -1, w: 3, h: 3, opacity: 0.9 });
    expect([outline, reach]).toEqual([{ width: 2, opacity: 1 }, 14]);
  });

  it('uses the vertical length only when it is separate', () => {
    expect(draw(profile('0;P;0l;4;0v;9;1b;0')).bars[2]?.h).toBe(4);
    expect(draw(profile('0;P;0l;4;0v;9;0g;1;1b;0')).bars[2]?.h).toBe(9);
    expect(draw(profile('0;P;0l;4;0v;0;0g;1;1b;0')).bars).toHaveLength(2);
  });

  it('can be empty', () => expect(draw(profile('0;P;0b;0;1b;0'))).toMatchObject({ bars: [], reach: 2 }));
});

it('has presets that are complete and different', () => {
  for (const { code } of PRESETS) {
    expect(format(profile(code))).toBe(code);
    expect(draw(profile(code)).bars.length).toBeGreaterThan(0);
  }
  expect(new Set(PRESETS.map((p) => p.code)).size).toBe(PRESETS.length);
});

it('puts dark crosshairs in front of a light background', () => {
  expect([sceneFor(profile('0;P;c;5')), sceneFor(profile('0;P;c;8;u;000000FF')), sceneFor(null)]).toEqual(['corner', 'wall', 'corner']);
});

describe('tiles', () => {
  it.each([
    [5, 200, 180, 1, 1], [1, 600, 400, 1, 1], [2, 600, 400, 2, 1], [3, 600, 400, 3, 1], [4, 600, 400, 2, 2], [6, 600, 400, 3, 2], [60, 600, 400, 4, 3], [9, 280, 180, 2, 1], [9, 600, 60, 1, 1], [0, 600, 400, 1, 1], [4, 0, 0, 1, 1],
  ])('for %i in %i × %i', (count, width, height, columns, rows) => expect(arrange(count, width, height)).toEqual({ columns, rows }));
});
