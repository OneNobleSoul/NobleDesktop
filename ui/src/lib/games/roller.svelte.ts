/** Milliseconds each face stays, slower towards the end. Together 600. */
const STEPS = [40, 45, 50, 60, 75, 95, 110, 125];

/** Shows a few other faces before the result stays. */
export class Roller<T> {
  face = $state.raw<T>();
  rolling = $state(false);
  /** The last result, also while the faces still change. */
  last: T | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;

  roll(result: T, other: () => T): void {
    this.clear();
    this.last = result;
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return void (this.face = result);
    this.rolling = true;
    const step = (i: number): void => {
      const done = i === STEPS.length;
      this.face = done ? result : other();
      if (done) this.rolling = false;
      else this.#timer = setTimeout(() => step(i + 1), STEPS[i]);
    };
    step(0);
  }

  clear(): void {
    clearTimeout(this.#timer);
    this.rolling = false;
    this.face = undefined;
  }
}
