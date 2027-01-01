// Moves plans with the mouse. Pointer events, because the window keeps native dragging for files.

const START_PX = 6;
const EDGE_PX = 44;
const SCROLL_PX = 9;
/** Rest above an arrow of the week that turns the page. */
const TURN_MS = 550;

interface Options {
  root: () => HTMLElement | undefined;
  /** Scrolls while a plan is held close to its edge. */
  view: () => HTMLElement | undefined;
  onturn: (weeks: number) => void;
  ondrop: (id: string, day: string) => void;
}

const dayAt = (x: number, y: number): string | undefined => document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-day]')?.dataset.day;

export class PlanDrag {
  /** Plan on the move. */
  id = $state<string | null>(null);
  /** Day under the pointer. Empty for the plans without one, null outside of all. */
  over = $state<string | null>(null);
  x = $state(0);
  y = $state(0);
  #start: { id: string; x: number; y: number; pointer: number } | null = null;
  #moved = false;
  #frame = 0;
  #turning = { by: 0, since: 0 };

  constructor(private readonly options: Options) {}

  /** For `pointerdown` on a card. Fingers scroll instead. */
  press(e: PointerEvent, id: string): void {
    this.#moved = false;
    if (e.button === 0 && e.pointerType !== 'touch') this.#start = { id, x: e.clientX, y: e.clientY, pointer: e.pointerId };
  }

  move(e: PointerEvent): void {
    const { root } = this.options;
    if (!this.#start || e.pointerId !== this.#start.pointer) return;
    if (this.id === null) {
      if (Math.hypot(e.clientX - this.#start.x, e.clientY - this.#start.y) < START_PX) return;
      // The card itself disappears when the page turns, so the whole view keeps the pointer.
      root()?.setPointerCapture(e.pointerId);
      this.id = this.#start.id;
      this.#moved = true;
      this.#frame = requestAnimationFrame(this.#tick);
    }
    this.x = e.clientX;
    this.y = e.clientY;
  }

  drop(e: PointerEvent): void {
    const { id } = this;
    const day = id === null ? undefined : dayAt(e.clientX, e.clientY);
    this.cancel();
    if (id !== null && day !== undefined) this.options.ondrop(id, day);
  }

  /** The browser reports a click after a drag as well. */
  click(e: MouseEvent): void {
    if (this.#moved && e.detail > 0) e.stopPropagation();
    this.#moved = false;
  }

  cancel(): void {
    cancelAnimationFrame(this.#frame);
    this.#start = null;
    this.#turning.by = 0;
    this.id = this.over = null;
  }

  #tick = (now: number): void => {
    const target = document.elementFromPoint(this.x, this.y);
    this.over = dayAt(this.x, this.y) ?? null;

    const by = Number(target?.closest<HTMLElement>('[data-turn]')?.dataset.turn ?? 0);
    if (by !== this.#turning.by) this.#turning = { by, since: now };
    else if (by && now - this.#turning.since > TURN_MS) {
      this.#turning.since = now;
      this.options.onturn(by);
    }

    const view = this.options.view();
    if (view && target && view.contains(target)) {
      const box = view.getBoundingClientRect();
      const pull = (at: number, from: number, to: number) => (at < from + EDGE_PX ? -SCROLL_PX : at > to - EDGE_PX ? SCROLL_PX : 0);
      view.scrollBy(pull(this.x, box.left, box.right), pull(this.y, box.top, box.bottom));
    }
    this.#frame = requestAnimationFrame(this.#tick);
  };
}
