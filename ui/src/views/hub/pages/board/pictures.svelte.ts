// Pictures of the open board: loading them, and taking in new ones.
import { call } from '$lib/ipc';
import type { BoardImage } from '$lib/types';

/** Longest side of the copies shown while a picture is small on the screen. */
export const SMALL = 512;
/** Pictures up to this size are cheap enough as they are. */
const LIGHT = 1100;
/** Pixels of an animation that needs too much memory to run while it is small on the screen. */
const HEAVY_GIF = 20e6;
const JOBS = 3;

export interface Picture {
  full: string;
  /** A light copy, the same as `full` for pictures that are small anyway. */
  small: string;
  /** Size in pixels, 0 until it is known. */
  width: number;
  height: number;
  failed: boolean;
}

export function loadImage(src: string): Promise<HTMLImageElement> {
  return new Promise((done, fail) => {
    const image = new Image();
    // Without it a canvas with this picture could not be exported.
    image.crossOrigin = 'anonymous';
    image.onload = () => done(image);
    image.onerror = () => fail(new Error('this is not a picture that can be read'));
    image.src = src;
  });
}

function canvasOf(image: HTMLImageElement, side: number, stretch = false): HTMLCanvasElement {
  // Some drawings do not say how large they are.
  const [width, height] = [image.naturalWidth || 1, image.naturalHeight || 1];
  const fit = side / Math.max(width, height);
  const scale = stretch ? fit : Math.min(1, fit);
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(width * scale));
  canvas.height = Math.max(1, Math.round(height * scale));
  const context = canvas.getContext('2d');
  if (!context) throw new Error('2D canvas unavailable');
  context.imageSmoothingQuality = 'high';
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  return canvas;
}

export class Pictures {
  #known = new Map<string, Picture>();
  #queue: (() => Promise<void>)[] = [];
  #busy = 0;
  #closed = false;

  /** Starts loading a picture at the first call. */
  get(file: string): Picture {
    const known = this.#known.get(file);
    if (known) return known;
    const picture = $state<Picture>({ full: '', small: '', width: 0, height: 0, failed: false });
    this.#known.set(file, picture);
    this.#queue.push(() => this.#load(file, picture));
    this.#next();
    return picture;
  }

  close(): void {
    this.#closed = true;
    this.#queue = [];
    for (const picture of this.#known.values()) if (picture.small !== picture.full) URL.revokeObjectURL(picture.small);
    this.#known.clear();
  }

  /** Only a few at once. Hundreds of large photos would otherwise be decoded at the same time. */
  #next(): void {
    while (this.#busy < JOBS && this.#queue.length) {
      this.#busy++;
      void this.#queue.shift()!().finally(() => {
        this.#busy--;
        this.#next();
      });
    }
  }

  async #load(file: string, picture: Picture): Promise<void> {
    try {
      const url = await call('board_image_url', { file });
      const image = await loadImage(url);
      const size = { width: image.naturalWidth, height: image.naturalHeight };
      let small = url;
      // The copy of an animation would stand still.
      if (Math.max(size.width, size.height) > LIGHT && (!file.endsWith('.gif') || size.width * size.height > HEAVY_GIF)) {
        const blob = await new Promise<Blob | null>((done) => canvasOf(image, SMALL).toBlob(done, 'image/webp', 0.85));
        if (blob && !this.#closed) small = URL.createObjectURL(blob);
      }
      Object.assign(picture, size, { full: url, small });
    } catch (e) {
      console.error('board_image_url', e);
      picture.failed = true;
    }
  }
}

// New pictures ------------------------------------------------------------------

/** Formats the backend stores as they are. The webview turns everything else it can show into PNG. */
const STORED = /^image\/(png|jpeg|webp|gif|bmp)$/;
const UNREADABLE = /not a picture that can be read/;
const MAX_SIDE = 4096;
/** Vector drawings have no pixels of their own. */
const VECTOR_SIDE = 1600;

function dataUrl(blob: Blob): Promise<string> {
  return new Promise((done, fail) => {
    const reader = new FileReader();
    reader.onload = () => done(String(reader.result));
    reader.onerror = () => fail(reader.error ?? new Error('unreadable'));
    reader.readAsDataURL(blob);
  });
}

async function asPng(src: string, vector: boolean): Promise<string> {
  const image = await loadImage(src);
  return canvasOf(image, vector ? VECTOR_SIDE : MAX_SIDE, vector).toDataURL('image/png');
}

export async function addBlob(blob: Blob, source = ''): Promise<BoardImage> {
  if (STORED.test(blob.type)) return call('board_image_add', { data: await dataUrl(blob), source });
  const url = URL.createObjectURL(blob);
  try {
    return await call('board_image_add', { data: await asPng(url, blob.type === 'image/svg+xml'), source });
  } finally {
    URL.revokeObjectURL(url);
  }
}

export async function addPath(path: string): Promise<BoardImage> {
  try {
    return await call('board_image_add', { path, source: '' });
  } catch (e) {
    if (!(e instanceof Error && UNREADABLE.test(e.message))) throw e;
    const url = await call('file_url', { path }).catch(() => Promise.reject(e));
    return call('board_image_add', { data: await asPng(url, /\.svg$/i.test(path)), source: '' });
  }
}
