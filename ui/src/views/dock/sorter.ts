// Dragging pinned apps to a new place.

const THRESHOLD = 6;

export interface SorterOptions {
  vertical: () => boolean;
  /** Slots that can be sorted, in order. */
  slots: () => HTMLElement[];
  onstart: () => void;
  /** Resolves when the list shows the new order. */
  oncommit: (from: number, to: number) => Promise<void>;
  onend: () => void;
}

/** Position in the list for a slot dragged by `delta`. Slots have the same size. */
export const targetIndex = (from: number, delta: number, slot: number, count: number): number => Math.max(0, Math.min(count - 1, from + Math.round(delta / slot)));

export class Sorter {
  /** True until the click that follows a drag is over. */
  dragged = false;
  private stop: (() => void) | undefined;

  constructor(private readonly options: SorterOptions) {}

  /** Call from `pointerdown` on a sortable slot. */
  press(event: PointerEvent, slot: HTMLElement): void {
    if (event.button !== 0) return;
    this.cancel();
    this.dragged = false;
    const vertical = this.options.vertical();
    const position = (e: PointerEvent) => (vertical ? e.clientY : e.clientX);
    const origin = position(event);
    let slots: HTMLElement[] = [];
    let from = -1;
    let to = -1;
    let size = 1;
    let delta = 0;
    const place = (el: HTMLElement, px: number) => (el.style.translate = px ? (vertical ? `0 ${px}px` : `${px}px`) : '');

    const move = (e: PointerEvent) => {
      delta = position(e) - origin;
      if (from < 0) {
        if (Math.abs(delta) < THRESHOLD) return;
        slots = this.options.slots();
        from = slots.indexOf(slot);
        if (from < 0 || slots.length < 2) return this.cancel();
        size = vertical ? slot.offsetHeight : slot.offsetWidth;
        this.dragged = true;
        slot.setPointerCapture(event.pointerId);
        slot.dataset.dragging = '';
        this.options.onstart();
      }
      to = targetIndex(from, delta, size, slots.length);
      slots.forEach((el, i) => {
        if (el === slot) place(el, delta);
        else place(el, i > from && i <= to ? -size : i < from && i >= to ? size : 0);
      });
    };
    const finish = () => {
      const moved = from >= 0;
      this.cancel();
      if (!moved) return;
      const rest = (to - from) * size;
      void this.options.oncommit(from, to).finally(() => {
        slots.forEach((el) => place(el, 0));
        const shift = delta - rest;
        const start = vertical ? `0 ${shift}px` : `${shift}px`;
        const animation = slot.animate([{ translate: start }, { translate: '0 0' }], { duration: 180, easing: 'cubic-bezier(0.2, 0.8, 0.2, 1)' });
        animation.onfinish = () => delete slot.dataset.dragging;
        this.options.onend();
      });
    };
    const abort = () => {
      this.cancel();
      slots.forEach((el) => place(el, 0));
      delete slot.dataset.dragging;
      if (from >= 0) this.options.onend();
    };
    const key = (e: KeyboardEvent) => e.key === 'Escape' && abort();

    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', finish);
    window.addEventListener('pointercancel', abort);
    window.addEventListener('keydown', key);
    this.stop = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', finish);
      window.removeEventListener('pointercancel', abort);
      window.removeEventListener('keydown', key);
    };
  }

  cancel(): void {
    this.stop?.();
    this.stop = undefined;
  }
}
