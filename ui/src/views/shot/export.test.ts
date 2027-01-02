// The promise of this editor: what is blacked out or pixelated is not in the file. These tests look at the pixels
// that leave. jsdom has no canvas, so this one is a small one of its own. It draws whole rectangles, and that is
// all black areas and tiles may use.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Editor } from './editor.svelte';
import { flatten } from './export';
import { touched, type Area, type Doc, type Mark } from './marks';
import { roughColors, tiles, tileSize } from './mosaic';
import { paint, type Context } from './paint';

type Pixel = [r: number, g: number, b: number];
type Blend = (below: number, above: number) => number;
const BLENDS: Record<string, Blend> = {
  'source-over': (_, above) => above,
  multiply: (below, above) => Math.round((below * above) / 255),
  screen: (below, above) => 255 - Math.round(((255 - below) * (255 - above)) / 255),
};

class Raster {
  #data = new Uint8ClampedArray(0);
  #width = 0;
  #height = 0;
  get width() { return this.#width; }
  set width(value: number) { this.#width = value; this.#data = new Uint8ClampedArray(this.#width * this.#height * 4); }
  get height() { return this.#height; }
  set height(value: number) { this.#height = value; this.#data = new Uint8ClampedArray(this.#width * this.#height * 4); }
  get data() { return this.#data; }

  at(x: number, y: number): Pixel {
    const i = (y * this.#width + x) * 4;
    return [this.#data[i]!, this.#data[i + 1]!, this.#data[i + 2]!];
  }
  set(x: number, y: number, pixel: Pixel): void {
    if (x < 0 || y < 0 || x >= this.#width || y >= this.#height) return;
    this.#data.set([...pixel, 255], (y * this.#width + x) * 4);
  }

  getContext() {
    const moved = { x: 0, y: 0 };
    const color = (text: string): Pixel => {
      const short = /^rgb\((\d+) (\d+) (\d+)\)$/.exec(text);
      return (short ? short.slice(1).map(Number) : [1, 3, 5].map((i) => parseInt(text.slice(i, i + 2), 16))) as Pixel;
    };
    const nothing = () => {};
    const context = {
      fillStyle: '#000000', globalAlpha: 1, globalCompositeOperation: 'source-over', shadowColor: '', filter: '',
      save: nothing, restore: nothing, beginPath: nothing, moveTo: nothing, lineTo: nothing, closePath: nothing, stroke: nothing, fill: nothing, strokeRect: nothing, strokeText: nothing, fillText: nothing,
      measureText: () => ({ fontBoundingBoxAscent: 10, fontBoundingBoxDescent: 3 }),
      translate: (x: number, y: number) => { moved.x += x; moved.y += y; },
      drawImage: (source: Raster, sx: number, sy: number, w: number, h: number, x: number, y: number) => {
        for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) this.set(x + i + moved.x, y + j + moved.y, source.at(sx + i, sy + j));
      },
      fillRect: (x: number, y: number, w: number, h: number) => {
        // Half a pixel would be a soft edge, and something of the picture would show through.
        expect([x, y, w, h].every(Number.isInteger)).toBe(true);
        expect([context.globalAlpha, context.shadowColor, context.filter]).toEqual([1, 'transparent', 'none']);
        const above = color(context.fillStyle);
        const blend = BLENDS[context.globalCompositeOperation]!;
        for (let j = y + moved.y; j < y + h + moved.y; j++) {
          for (let i = x + moved.x; i < x + w + moved.x; i++) {
            if (i < 0 || j < 0 || i >= this.#width || j >= this.#height) continue;
            const below = this.at(i, j);
            this.set(i, j, below.map((part, k) => blend(part, above[k]!)) as Pixel);
          }
        }
      },
    };
    return context;
  }

  /** Width, height and the pixels instead of a PNG. */
  toBlob(done: (blob: unknown) => void): void {
    const bytes = new Uint8Array([this.#width, this.#height, ...this.#data]);
    done({ arrayBuffer: () => Promise.resolve(bytes.buffer) });
  }
}

const WIDTH = 120;
const HEIGHT = 80;
const MARK = 0xe7;
/** Every pixel of the original is different, and none is black. */
const original = (x: number, y: number): Pixel => [x + 1, y + 1, MARK];

function picture(pixel = original): Raster {
  const raster = Object.assign(new Raster(), { width: WIDTH, height: HEIGHT });
  for (let y = 0; y < HEIGHT; y++) for (let x = 0; x < WIDTH; x++) raster.set(x, y, pixel(x, y));
  return raster;
}

interface File { width: number; height: number; at: (x: number, y: number) => Pixel }
async function exported(doc: Doc, source = picture()): Promise<File> {
  const [width, height, ...data] = await flatten(source as unknown as CanvasImageSource, doc);
  return { width: width!, height: height!, at: (x, y) => data.slice((y * width! + x) * 4, (y * width! + x) * 4 + 3) as Pixel };
}

const has = ({ x, y, w, h }: Area, px: number, py: number) => px >= x && py >= y && px < x + w && py < y + h;

/** Exactly the area is black, and every other pixel is the original. */
function expectBlack(file: File, areas: Area[], crop: Area = { x: 0, y: 0, w: WIDTH, h: HEIGHT }): void {
  expect([file.width, file.height]).toEqual([crop.w, crop.h]);
  const wrong: string[] = [];
  for (let y = 0; y < crop.h; y++) {
    for (let x = 0; x < crop.w; x++) {
      const [px, py] = [x + crop.x, y + crop.y];
      const expected = areas.some((area) => has(area, px, py)) ? [0, 0, 0] : original(px, py);
      if (String(file.at(x, y)) !== String(expected)) wrong.push(`${px},${py}: ${file.at(x, y)}`);
    }
  }
  expect(wrong).toEqual([]);
}

beforeEach(() => {
  const create = document.createElement.bind(document);
  vi.spyOn(document, 'createElement').mockImplementation(((name: string) => (name === 'canvas' ? new Raster() : create(name))) as typeof document.createElement);
});
afterEach(() => vi.restoreAllMocks());

const open = () => new Editor({ width: WIDTH, height: HEIGHT }, 1);
const size = { width: WIDTH, height: HEIGHT };

describe('a black area', () => {
  it('leaves nothing below and everything beside it', async () => {
    const editor = open();
    const area = { x: 10, y: 20, w: 30, h: 12 };
    editor.add({ kind: 'black', area });
    expectBlack(await exported(editor.doc), [area]);
  });

  it('reaches every edge of the picture', async () => {
    const editor = open();
    const corners = [[-5, -5, 7.2, 3.1], [113.5, -1, 300, 9], [-4, 70.4, 6, 900], [110.9, 74.1, 120, 80]].map(([a, b, c, d]) => touched({ x: a!, y: b! }, { x: c!, y: d! }, size));
    for (const area of corners) editor.add({ kind: 'black', area });
    const file = await exported(editor.doc);
    expectBlack(file, corners);
    for (const [x, y] of [[0, 0], [WIDTH - 1, 0], [0, HEIGHT - 1], [WIDTH - 1, HEIGHT - 1]]) expect(file.at(x!, y!)).toEqual([0, 0, 0]);
  });

  it('covers what the pointer has touched at every zoom and every scale of Windows', async () => {
    for (const ratio of [1, 1.25, 1.5, 1.75, 2.25]) {
      for (const zoom of [0.37, 0.5, 1, 1.25, 3.1]) {
        const scale = zoom / ratio;
        // From here to there on the screen, in CSS pixels with a part behind the comma.
        const [from, to] = [{ x: 7.3, y: 5.9 }, { x: 41.7, y: 22.2 }].map(({ x, y }) => ({ x: x / scale, y: y / scale }));
        const area = touched(from!, to!, size);
        const editor = open();
        editor.add({ kind: 'black', area });
        const file = await exported(editor.doc);
        for (let y = Math.floor(from!.y); y < Math.min(to!.y, HEIGHT); y++) for (let x = Math.floor(from!.x); x < Math.min(to!.x, WIDTH); x++) expect(file.at(x, y)).toEqual([0, 0, 0]);
      }
    }
  });

  it('comes and goes with undo and redo', async () => {
    const editor = open();
    const [first, second] = [{ x: 0, y: 0, w: 9, h: 9 }, { x: 50, y: 40, w: 20, h: 20 }];
    editor.add({ kind: 'black', area: first });
    editor.add({ kind: 'black', area: second });
    editor.undo();
    expectBlack(await exported(editor.doc), [first]);
    editor.redo();
    expectBlack(await exported(editor.doc), [first, second]);
    editor.undo();
    editor.undo();
    expectBlack(await exported(editor.doc), []);
    editor.redo();
    editor.redo();
    expectBlack(await exported(editor.doc), [first, second]);
  });

  it('stays in its place when the picture is cropped, before and after', async () => {
    const editor = open();
    const area = { x: 20, y: 20, w: 40, h: 20 };
    const crop = { x: 31, y: 7, w: 50, h: 25 };
    editor.add({ kind: 'black', area });
    editor.use('crop');
    editor.frame = crop;
    editor.applyCrop();
    expectBlack(await exported(editor.doc), [area], crop);
    const other = { x: 70, y: 25, w: 50, h: 30 };
    editor.add({ kind: 'black', area: other });
    expectBlack(await exported(editor.doc), [area, other], crop);
    editor.undo();
    editor.undo();
    expectBlack(await exported(editor.doc), [area]);
  });

  it('does not get brighter below a highlight', async () => {
    const area = { x: 20, y: 20, w: 40, h: 20 };
    for (const dark of [true, false]) {
      const editor = open();
      editor.add({ kind: 'black', area });
      editor.add({ kind: 'highlight', area: { x: 10, y: 10, w: 80, h: 50 }, color: '#ffcf1a', dark });
      const file = await exported(editor.doc);
      const seen = new Set<string>();
      for (let y = area.y; y < area.y + area.h; y++) for (let x = area.x; x < area.x + area.w; x++) seen.add(String(file.at(x, y)));
      expect(seen.size).toBe(1);
    }
  });
});

describe('a pixelated area', () => {
  const area = { x: 13, y: 9, w: 61, h: 33 };
  const mosaic: Mark = { kind: 'mosaic', area, tile: tileSize(area, 1), colors: ['#ffffff', '#112233'], seed: 77 };

  it('is the same for two different secrets', async () => {
    const files = await Promise.all([original, (x: number, y: number): Pixel => [(x * 7) % 251, (y * 13) % 241, (x * y) % 239]].map(async (pixel) => {
      const editor = open();
      editor.add(mosaic);
      return { pixel, file: await exported(editor.doc, picture(pixel)) };
    }));
    for (let y = 0; y < HEIGHT; y++) {
      for (let x = 0; x < WIDTH; x++) {
        if (has(area, x, y)) expect(files[0]!.file.at(x, y)).toEqual(files[1]!.file.at(x, y));
        else for (const { pixel, file } of files) expect(file.at(x, y)).toEqual(pixel(x, y));
      }
    }
  });

  it('covers its area without a gap, also where the tiles do not fit', () => {
    for (const tile of [12, 13, 40, 200]) {
      const counts = new Map<string, number>();
      for (const { x, y, w, h } of tiles(area, tile, ['#ffffff', '#000000'], 5)) {
        for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) counts.set(`${i},${j}`, (counts.get(`${i},${j}`) ?? 0) + 1);
      }
      expect(counts.size).toBe(area.w * area.h);
      expect(Math.max(...counts.values())).toBe(1);
      expect([...counts.keys()].every((key) => has(area, Number(key.split(',')[0]), Number(key.split(',')[1])))).toBe(true);
    }
  });

  it('is another pattern with another seed', () => {
    const colors = (seed: number) => tiles(area, 12, ['#ffffff', '#000000'], seed).map(({ color }) => color);
    expect(colors(1)).toEqual(colors(1));
    expect(colors(1)).not.toEqual(colors(2));
  });

  it('keeps only two rough colours of the content', () => {
    const pixels = (...groups: [count: number, r: number, g: number, b: number][]) => new Uint8ClampedArray(groups.flatMap(([count, ...rgb]) => Array.from({ length: count }, () => [...rgb, 255]).flat()));
    expect(roughColors(pixels([900, 250, 251, 249], [90, 38, 21, 30], [9, 255, 0, 0]))).toEqual(['#ffffff', '#240000']);
    // A little change below does not change them.
    expect(roughColors(pixels([880, 244, 242, 255], [110, 60, 2, 9], [9, 0, 0, 255]))).toEqual(['#ffffff', '#240000']);
    // One colour only still looks pixelated, and its second colour comes from the first alone.
    expect(roughColors(pixels([50, 255, 255, 255]))).toEqual(['#ffffff', '#929292']);
    expect(roughColors(pixels([50, 8, 8, 8]))).toEqual(['#000000', '#6d6d6d']);
  });
});

it('asks for frames until the PNG is there, because Chromium makes it between them', async () => {
  const frames = vi.spyOn(window, 'requestAnimationFrame');
  const toBlob = Raster.prototype.toBlob;
  vi.spyOn(Raster.prototype, 'toBlob').mockImplementation(async function (this: Raster, done) {
    await vi.waitFor(() => expect(frames.mock.calls.length).toBeGreaterThan(3));
    toBlob.call(this, done);
  });
  await exported({ crop: { x: 0, y: 0, w: 2, h: 2 }, marks: [] });
  const asked = frames.mock.calls.length;
  await new Promise((over) => setTimeout(over, 60));
  expect(frames).toHaveBeenCalledTimes(asked);
});

it('never looks at the picture while painting black and tiles', () => {
  const calls: string[] = [];
  const blind = new Proxy({}, {
    get: (_, name) => (...rest: unknown[]) => void calls.push(`${String(name)}/${rest.length}`),
    set: () => true,
  }) as unknown as Context;
  paint(blind, { kind: 'black', area: { x: 1, y: 2, w: 3, h: 4 } });
  paint(blind, { kind: 'mosaic', area: { x: 1, y: 2, w: 3, h: 4 }, tile: 12, colors: ['#ffffff', '#000000'], seed: 1 });
  expect(new Set(calls)).toEqual(new Set(['save/0', 'fillRect/4', 'restore/0']));
});
