/**
 * Calls `step` as often as it asks for: 0 for the next frame, otherwise the pause in ms.
 * Nothing runs while the window is hidden.
 */
export class Loop {
  #frame = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #last = 0;
  #running = false;

  constructor(private readonly step: (dt: number) => number) {}

  start(): void {
    if (this.#running) return;
    this.#running = true;
    this.#last = performance.now();
    document.addEventListener('visibilitychange', this.#visibility);
    this.kick();
  }

  stop(): void {
    this.#running = false;
    this.#cancel();
    document.removeEventListener('visibilitychange', this.#visibility);
  }

  /** Cuts a pause short because something happened. */
  kick(): void {
    this.#cancel();
    if (this.#running && !document.hidden) this.#frame = requestAnimationFrame(this.#tick);
  }

  #cancel(): void {
    cancelAnimationFrame(this.#frame);
    clearTimeout(this.#timer);
  }

  readonly #visibility = (): void => {
    this.#last = performance.now();
    this.kick();
  };

  readonly #tick = (now: number): void => {
    const dt = Math.max(0, now - this.#last) / 1000;
    this.#last = now;
    const wait = this.step(dt);
    if (!this.#running) return;
    if (wait === 0) this.#frame = requestAnimationFrame(this.#tick);
    else this.#timer = setTimeout(() => (this.#frame = requestAnimationFrame(this.#tick)), wait);
  };
}
