import { paintFallback } from './fallback';
import { ScenePainter, type SceneProgram } from './painter';
import { fadeStep, nextDue, sceneTime } from './time';
import type { SceneOptions } from './types';

/** Length of the crossfade when scene, colours or seed change. */
const FADE_MS = 700;
/** Below this distance the parallax has arrived and needs no more frames. */
const SETTLED = 0.002;
/** Timers are imprecise, so the last stretch before a frame is left to requestAnimationFrame. */
const TIMER_SLACK_MS = 6;
const CENTER = { x: 0.5, y: 0.5 };

const same = (a: SceneOptions, b: SceneOptions): boolean =>
  a.seed === b.seed && a.speed === b.speed && (a.palette === b.palette || JSON.stringify(a.palette) === JSON.stringify(b.palette));

/** Draws one scene into a canvas. */
export class SceneRenderer {
  private painter: ScenePainter | null;
  private options: SceneOptions;
  private program: SceneProgram | null = null;
  private paused = false;
  private destroyed = false;
  private drawn = false;
  private scheduled = false;
  private frame = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private lastDraw = 0;
  private due = 0;
  /** 0..1 while a crossfade runs, 1 otherwise. */
  private fade = 1;
  /** Smoothed pointer, -1..1 from the centre. */
  private pointer = { x: 0, y: 0 };
  /** Canvas in device pixels, before the render scale. */
  private size = { width: 0, height: 0 };
  private compiling = 0;
  private observer: ResizeObserver;
  private calm = matchMedia('(prefers-reduced-motion: reduce)');

  constructor(private readonly canvas: HTMLCanvasElement, options: SceneOptions) {
    this.options = { ...options };
    this.painter = ScenePainter.create(canvas);
    canvas.addEventListener('webglcontextlost', this.onLost);
    canvas.addEventListener('webglcontextrestored', this.onRestored);
    document.addEventListener('visibilitychange', this.wake);
    this.calm.addEventListener('change', this.wake);
    this.observer = new ResizeObserver(this.onResize);
    try {
      this.observer.observe(canvas, { box: 'device-pixel-content-box' });
    } catch {
      this.observer.observe(canvas);
    }
    this.fit(canvas.clientWidth * devicePixelRatio, canvas.clientHeight * devicePixelRatio);
    void this.load();
  }

  update(options: Partial<SceneOptions>): void {
    const before = this.options;
    this.options = { ...before, ...options };
    if (this.options.scale !== before.scale) this.fit(this.size.width, this.size.height);
    if (this.options.scene !== before.scene) void this.load();
    else if (!same(this.options, before)) this.bind();
    this.wake();
  }

  setPaused(paused: boolean): void {
    this.paused = paused;
    this.wake();
  }

  destroy(): void {
    this.destroyed = true;
    this.stop();
    this.observer.disconnect();
    this.canvas.removeEventListener('webglcontextlost', this.onLost);
    this.canvas.removeEventListener('webglcontextrestored', this.onRestored);
    document.removeEventListener('visibilitychange', this.wake);
    this.calm.removeEventListener('change', this.wake);
    this.painter?.release();
    this.painter = null;
  }

  private onLost = (event: Event): void => {
    event.preventDefault();
    this.program = null;
    this.stop();
  };

  private onRestored = (): void => {
    if (this.destroyed) return;
    this.painter = ScenePainter.create(this.canvas);
    void this.load();
  };

  private onResize = (entries: ResizeObserverEntry[]): void => {
    const entry = entries.at(-1);
    if (!entry) return;
    const exact = entry.devicePixelContentBoxSize?.[0];
    if (exact) this.fit(exact.inlineSize, exact.blockSize);
    else this.fit(entry.contentRect.width * devicePixelRatio, entry.contentRect.height * devicePixelRatio);
  };

  /** Resizing clears the canvas, so the picture is drawn again before the browser paints. */
  private fit(width: number, height: number): void {
    this.size = { width, height };
    if (width < 1 || height < 1) return;
    const w = Math.max(1, Math.round(width * this.options.scale));
    const h = Math.max(1, Math.round(height * this.options.scale));
    if (!this.painter) {
      this.canvas.width = w;
      this.canvas.height = h;
      this.still();
    } else if (this.painter.resize(w, h) && this.program) {
      this.fade = 1;
      this.draw(performance.now());
    }
  }

  /** The running scene stays visible until the next one is compiled. */
  private async load(): Promise<void> {
    const { painter } = this;
    if (!painter) return this.still();
    const ticket = ++this.compiling;
    const program = await painter.compile(this.options.scene);
    if (!program) return;
    if (this.destroyed || ticket !== this.compiling || painter !== this.painter) {
      painter.gl.deleteProgram(program.program);
      return;
    }
    if (this.program) painter.gl.deleteProgram(this.program.program);
    this.program = program;
    this.bind();
    this.wake();
  }

  /** Hands palette and seed to the shader and fades over to them. */
  private bind(): void {
    if (!this.painter) return this.still();
    if (!this.program) return;
    this.painter.use(this.program, this.options.palette, this.options.seed);
    this.fade = this.drawn ? 0 : 1;
  }

  private still(): void {
    if (this.canvas.width < 1 || this.canvas.height < 1) return;
    paintFallback(this.canvas, this.options.palette);
    this.report();
  }

  private report(): void {
    if (this.drawn) return;
    this.drawn = true;
    this.options.onFirstFrame?.();
  }

  private get animated(): boolean {
    return this.options.fps > 0 && this.options.speed > 0 && !this.calm.matches;
  }

  /** How far the smoothed pointer still is from the real one. */
  private get drift(): number {
    if (!this.animated) return 0;
    const target = this.options.pointer ?? CENTER;
    return Math.abs(target.x * 2 - 1 - this.pointer.x) + Math.abs(target.y * 2 - 1 - this.pointer.y);
  }

  /** Starts the loop when there is something to show. It ends by itself. */
  private wake = (): void => {
    if (this.scheduled || this.destroyed || !this.program) return;
    if (this.drawn && (document.hidden || (this.paused && this.fade >= 1))) return;
    this.request();
  };

  private request = (): void => {
    this.scheduled = true;
    this.frame = requestAnimationFrame(this.tick);
  };

  private stop(): void {
    this.scheduled = false;
    cancelAnimationFrame(this.frame);
    clearTimeout(this.timer);
  }

  private tick = (now: number): void => {
    this.scheduled = false;
    this.draw(now);
    const live = this.animated && !this.paused;
    if (document.hidden || (!live && this.fade >= 1 && this.drift < SETTLED)) return;
    this.due = nextDue(this.due, now, this.options.fps || 60);
    const wait = this.due - performance.now() - TIMER_SLACK_MS;
    this.scheduled = true;
    if (wait > 1) this.timer = setTimeout(this.request, wait);
    else this.request();
  };

  private draw(now: number): void {
    const { painter, program } = this;
    if (!painter || !program || painter.lost || this.size.width < 1) return;
    const elapsed = Math.min(now - this.lastDraw, 100);
    this.lastDraw = now;
    this.followPointer(program, elapsed);

    let alpha = 1;
    if (this.fade < 1) {
      const next = Math.min(1, this.fade + elapsed / FADE_MS);
      alpha = fadeStep(this.fade, next);
      this.fade = next;
    }
    painter.drawAt(program, sceneTime(), this.options.speed, alpha);
    this.report();
  }

  private followPointer(program: SceneProgram, elapsed: number): void {
    if (this.animated) {
      const target = this.options.pointer ?? CENTER;
      const k = 1 - Math.exp(-elapsed / 260);
      this.pointer.x += (target.x * 2 - 1 - this.pointer.x) * k;
      this.pointer.y += (target.y * 2 - 1 - this.pointer.y) * k;
    }
    this.painter?.gl.uniform2f(program.at.uPointer, this.pointer.x, -this.pointer.y);
  }
}
