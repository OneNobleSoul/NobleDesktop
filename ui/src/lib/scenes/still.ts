import { sceneSource } from './catalog';
import { paintFallback } from './fallback';
import { LruCache } from './lru';
import { ScenePainter, type SceneProgram } from './painter';
import type { SceneOptions } from './types';

export type StillOptions = Pick<SceneOptions, 'scene' | 'palette' | 'seed'> & { speed?: number };

const CACHE_PIXELS = 12_000_000;
const CACHED_PROGRAMS = 12;
/** Larger stills are drawn in bands of about this many pixels, with a pause for the page in between. */
const BAND_PIXELS = 600_000;
/** The shared context is given back when nobody needed a still for this long. */
const IDLE_MS = 60_000;
/** Time of stills that do not ask for one. Every scene has settled into its typical picture. */
const DEFAULT_TIME = 1200;

interface Shared { painter: ScenePainter; programs: LruCache<SceneProgram> }

const cache = new LruCache<HTMLCanvasElement>(CACHE_PIXELS);
const running = new Map<string, Promise<HTMLCanvasElement>>();
let shared: Shared | null = null;
let queue: Promise<unknown> = Promise.resolve();
let idle: ReturnType<typeof setTimeout> | undefined;

const pause = () => new Promise<void>((done) => setTimeout(done));

export function stillKey(o: StillOptions, width: number, height: number, time: number): string {
  const p = o.palette;
  return [o.scene, o.seed, o.speed ?? 1, width, height, time, p.scheme, p.bg, p.surface, p.text, p.muted, p.accent, p.accent2].join('|');
}

function blank(width: number, height: number): HTMLCanvasElement {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  return canvas;
}

function copy(source: HTMLCanvasElement): HTMLCanvasElement {
  const canvas = blank(source.width, source.height);
  canvas.getContext('2d')?.drawImage(source, 0, 0);
  return canvas;
}

function open(): Shared | null {
  if (shared && !shared.painter.lost) return shared;
  const painter = ScenePainter.create(blank(1, 1));
  shared = painter && { painter, programs: new LruCache<SceneProgram>(CACHED_PROGRAMS, (p) => painter.gl.deleteProgram(p.program)) };
  return shared;
}

function close(): void {
  shared?.painter.release();
  shared = null;
}

async function paint(o: StillOptions, width: number, height: number, time: number, retry = true): Promise<HTMLCanvasElement> {
  const out = blank(width, height);
  const context = open();
  let program = context?.programs.get(o.scene) ?? null;
  if (context && !program) {
    program = await context.painter.compile(o.scene);
    if (program) context.programs.set(o.scene, program);
  }
  if (context?.painter.lost && retry) return paint(o, width, height, time, false);
  if (!context || !program) {
    paintFallback(out, o.palette);
    return out;
  }
  const { painter } = context;
  const { gl } = painter;
  painter.resize(width, height);
  painter.use(program, o.palette, o.seed);
  const rows = Math.max(1, Math.ceil(BAND_PIXELS / width));
  gl.enable(gl.SCISSOR_TEST);
  for (let y = 0; y < height; y += rows) {
    if (y > 0) await pause();
    gl.scissor(0, y, width, rows);
    painter.drawAt(program, time, o.speed ?? 1);
    gl.flush();
  }
  gl.disable(gl.SCISSOR_TEST);
  if (painter.lost && retry) return paint(o, width, height, time, false);
  out.getContext('2d')?.drawImage(painter.canvas, 0, 0);
  return out;
}

/**
 * Still image for thumbnails and for the backdrop of glass. Uses one shared WebGL context and a cache.
 * `time` is the value of sceneTime(). Without it every scene shows its typical picture.
 * The returned canvas belongs to the caller.
 */
export async function renderStill(options: StillOptions, width: number, height: number, time?: number): Promise<HTMLCanvasElement> {
  const w = Math.max(1, Math.round(width));
  const h = Math.max(1, Math.round(height));
  const at = time ?? sceneSource(options.scene).still ?? DEFAULT_TIME;
  const key = stillKey(options, w, h, at);
  const hit = cache.get(key);
  if (hit) return copy(hit);

  let job = running.get(key);
  if (!job) {
    clearTimeout(idle);
    const next = queue.then(() => paint(options, w, h, at));
    queue = next.catch(() => {});
    job = next.then((canvas) => {
      // The running time never comes back, so only typical pictures are worth keeping.
      if (time === undefined) cache.set(key, canvas, w * h);
      return canvas;
    }).finally(() => {
      running.delete(key);
      clearTimeout(idle);
      if (running.size === 0) idle = setTimeout(close, IDLE_MS);
    });
    running.set(key, job);
  }
  return copy(await job);
}
