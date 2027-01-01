import type { Metrics } from './layout';
import { createSlots, magnify, type Slots } from './magnify';

/**
 * Applies the magnification to the slots of a bar. Frames are only requested
 * while the pointer moves or the effect fades, never at rest.
 */
export class Magnifier {
  private slots: Slots = createSlots(0);
  private parts: { slot: HTMLElement; art: HTMLElement | null }[] = [];
  private amount = 0;
  private target = 0;
  private at = 0;
  private last = 0;
  private frame = 0;

  constructor(
    private readonly bar: HTMLElement,
    private readonly metrics: () => Metrics,
    private readonly vertical: () => boolean,
    /** Called after every change with the growth of the bar. */
    private readonly changed: (before: number, after: number) => void,
  ) {}

  /** Reads the resting layout. Transforms do not influence the offsets. */
  measure(): void {
    const vertical = this.vertical();
    this.parts = [...this.bar.querySelectorAll<HTMLElement>('[data-slot]')].map((slot) => ({ slot, art: slot.querySelector<HTMLElement>('[data-art]') }));
    this.slots = createSlots(this.parts.length);
    this.parts.forEach(({ slot, art }, i) => {
      this.slots.start[i] = vertical ? slot.offsetTop : slot.offsetLeft;
      this.slots.size[i] = vertical ? slot.offsetHeight : slot.offsetWidth;
      this.slots.grows[i] = art ? 1 : 0;
    });
    this.apply();
  }

  /** Pointer position along the bar. */
  move(at: number): void {
    // The effect starts where the pointer enters, it does not travel there.
    this.at = at;
    this.target = 1;
    this.request();
  }

  leave(): void {
    if (this.target === 0) return;
    this.target = 0;
    this.request();
  }

  /** Centre of a slot including its movement. */
  centre(slot: HTMLElement): number {
    const i = this.parts.findIndex((p) => p.slot === slot);
    return i < 0 ? 0 : this.slots.start[i]! + this.slots.size[i]! / 2 + this.slots.shift[i]!;
  }

  destroy(): void {
    cancelAnimationFrame(this.frame);
  }

  private request(): void {
    if (!this.frame) this.frame = requestAnimationFrame(this.tick);
  }

  private readonly tick = (now: number): void => {
    this.frame = 0;
    const elapsed = Math.min(50, now - (this.last || now - 16));
    if (this.amount !== this.target) {
      const step = elapsed / (this.target ? 130 : 190);
      this.amount = this.target ? Math.min(1, this.amount + step) : Math.max(0, this.amount - step);
    }
    this.apply();
    const moving = this.amount !== this.target;
    this.last = moving ? now : 0;
    if (moving) this.request();
  };

  private apply(): void {
    const { max, reach } = this.metrics();
    const s = this.slots;
    magnify(s, this.at, this.amount * this.amount * (3 - 2 * this.amount), max, reach);
    const vertical = this.vertical();
    for (let i = 0; i < s.count; i++) {
      const { slot, art } = this.parts[i]!;
      const shift = Math.abs(s.shift[i]!) < 0.05 ? '' : `${s.shift[i]!.toFixed(2)}px`;
      slot.style.translate = shift && vertical ? `0 ${shift}` : shift;
      if (art) art.style.scale = s.scale[i]! < 1.001 ? '' : s.scale[i]!.toFixed(4);
    }
    this.changed(s.before, s.after);
  }
}
