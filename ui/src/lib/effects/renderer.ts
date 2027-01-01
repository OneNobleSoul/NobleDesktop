import type { EffectKind } from '../types';
import type { EffectOptions } from './index';
import { clamp } from './math';
import { resetTransform, type ParticleSystem, type Stage } from './stage';
import { createSystem } from './systems';

const FADE_SECONDS = 0.7;
/** After a pause or a dropped frame particles continue instead of jumping. */
const MAX_STEP = 0.05;

/**
 * Particle layer above the desktop. Draws into a transparent canvas that needs a size from CSS.
 * The frame loop runs only while something is visible.
 */
export class EffectRenderer {
  readonly #canvas: HTMLCanvasElement;
  readonly #stage: Stage | null;
  readonly #resize: ResizeObserver;
  readonly #calm = window.matchMedia('(prefers-reduced-motion: reduce)');
  #options: EffectOptions;
  #system: ParticleSystem | undefined;
  /** What `#system` was built for. A difference to the options fades it out first. */
  #built: { kind: EffectKind; color: string } | undefined;
  #paused = false;
  #fade = 0;
  #last = 0;
  #time = 0;
  #frame = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor(canvas: HTMLCanvasElement, options: EffectOptions) {
    this.#canvas = canvas;
    this.#options = { ...options };
    const ctx = canvas.getContext('2d');
    this.#stage = ctx && { ctx, px: 1, w: 0, h: 0 };
    this.#resize = new ResizeObserver(() => this.#fit());
    this.#resize.observe(canvas);
    this.#calm.addEventListener('change', this.#wake);
    document.addEventListener('visibilitychange', this.#wake);
    this.#wake();
  }

  update(options: Partial<EffectOptions>): void {
    this.#options = { ...this.#options, ...options };
    this.#tune();
    this.#wake();
  }

  setPaused(paused: boolean): void {
    this.#paused = paused;
    this.#wake();
  }

  destroy(): void {
    this.#sleep();
    this.#resize.disconnect();
    this.#calm.removeEventListener('change', this.#wake);
    document.removeEventListener('visibilitychange', this.#wake);
    this.#system = undefined;
  }

  get #wanted(): boolean {
    const { kind, intensity } = this.#options;
    return kind !== 'none' && intensity > 0 && !this.#paused && !this.#calm.matches;
  }

  get #outdated(): boolean {
    return this.#built?.kind !== this.#options.kind || this.#built.color !== this.#options.color;
  }

  /** Starts the loop when there is something to do, and only once. */
  readonly #wake = (): void => {
    if (document.hidden) return this.#sleep();
    if (this.#frame || !this.#stage || (!this.#wanted && !this.#system)) return;
    clearTimeout(this.#timer);
    this.#last = performance.now();
    this.#frame = requestAnimationFrame(this.#loop);
  };

  #sleep(): void {
    cancelAnimationFrame(this.#frame);
    clearTimeout(this.#timer);
    this.#frame = 0;
  }

  readonly #loop = (now: number): void => {
    this.#frame = requestAnimationFrame(this.#loop);
    const system = this.#system;
    const elapsed = now - this.#last;
    // Fast displays skip frames instead of drawing more than the movement needs.
    if (system && elapsed < 1000 / system.fps - 3) return;
    this.#last = now;
    const wait = this.#draw(clamp(elapsed / 1000, 0, MAX_STEP));
    if (wait === 0) return;
    this.#sleep();
    if (wait < Infinity) this.#timer = setTimeout(this.#wake, wait);
  };

  /** Draws one frame and returns the time until the next one in ms, 0 for the next possible one. */
  #draw(dt: number): number {
    const stage = this.#stage!;
    const visible = this.#wanted && !this.#outdated;
    this.#fade = clamp(this.#fade + (visible ? dt : -dt * 2) / FADE_SECONDS, 0, 1);
    this.#clear(stage);

    if (this.#fade === 0 && !visible) {
      this.#system = undefined;
      this.#built = undefined;
      if (!this.#wanted) return Infinity;
      const { kind, color } = this.#options;
      this.#system = createSystem(kind, color);
      this.#built = { kind, color };
      this.#fit();
      return 0;
    }

    if (!this.#system || stage.w === 0) return Infinity;
    this.#time += dt;
    const wait = this.#system.frame(stage, dt, this.#time);
    if (this.#fade < 1) this.#dimAll(stage);
    return visible ? wait : 0;
  }

  #clear(stage: Stage): void {
    stage.ctx.setTransform(1, 0, 0, 1, 0, 0);
    stage.ctx.clearRect(0, 0, this.#canvas.width, this.#canvas.height);
    stage.ctx.globalAlpha = 1;
    stage.ctx.globalCompositeOperation = 'source-over';
    resetTransform(stage);
  }

  #dimAll(stage: Stage): void {
    const { ctx } = stage;
    resetTransform(stage);
    ctx.globalCompositeOperation = 'destination-in';
    ctx.globalAlpha = this.#fade;
    ctx.fillRect(0, 0, stage.w, stage.h);
  }

  #fit(): void {
    const stage = this.#stage;
    if (!stage) return;
    stage.w = this.#canvas.clientWidth;
    stage.h = this.#canvas.clientHeight;
    stage.px = Math.min(window.devicePixelRatio || 1, this.#system?.maxScale ?? 1);
    const width = Math.max(1, Math.round(stage.w * stage.px));
    const height = Math.max(1, Math.round(stage.h * stage.px));
    if (this.#canvas.width !== width) this.#canvas.width = width;
    if (this.#canvas.height !== height) this.#canvas.height = height;
    this.#tune();
    this.#wake();
  }

  #tune(): void {
    if (this.#stage && this.#stage.w > 0) this.#system?.tune(this.#stage, this.#options.intensity, this.#options.wind);
  }
}
