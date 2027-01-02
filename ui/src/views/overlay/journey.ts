// The way to another monitor. Two animals go together: nobody crosses before both are off the screen.
import type { Brain } from '$lib/companion/brain';
import type { Side } from '$lib/companion/brain/mover';

export type Traveller = Pick<Brain, 'leave' | 'stay' | 'enter' | 'act' | 'size'>;

/** The second one comes in so far behind the first, as a share of its size. */
export const BEHIND = 0.9;
/** Seconds one of them waits outside for another that does not come. Longer than most bubbles stay open. */
const WAIT = 40;

export class Journey {
  /** They go because they were told to, not because they like to. */
  told = false;
  private goal: number | null = null;
  private side: Side = 'right';
  private out: readonly Traveller[] = [];
  private waited = 0;
  private asks = false;

  /** `cross` hands them over to another monitor and answers false when that is not possible. */
  constructor(private readonly group: () => readonly Traveller[], private readonly cross: (to: number) => Promise<boolean>) {}

  /** Walks off the screen on that side. With `unseen` nobody would see them walk. */
  depart(to: number, side: Side, told: boolean, unseen = false): void {
    Object.assign(this, { goal: to, side, told });
    if (unseen) void this.go();
    else for (const one of this.group()) if (!this.out.includes(one)) one.leave(side, told);
  }

  /** It is off the screen. */
  left(one: Traveller, side: Side): void {
    // Since it set off it belongs to another group.
    if (this.goal === null) return one.enter(side);
    if (!this.out.length) this.waited = 0;
    this.out = [...this.out, one];
    // The others run after it, so it does not wait long.
    if (!this.told) for (const other of this.group()) if (!this.out.includes(other)) other.leave(side, true);
    this.step(0);
  }

  step(dt: number): void {
    if (!this.out.length || this.goal === null) return;
    const group = this.group();
    for (const one of this.out) if (!group.includes(one)) one.enter(this.side);
    this.out = this.out.filter((one) => group.includes(one));
    if (!this.out.length) return;
    const behind = group.filter((one) => !this.out.includes(one));
    if (!behind.length) return void this.go();
    // Nobody vanishes while it walks, falls or hangs in the hand. One that rests is kept by its menu or a bubble.
    if (behind.every((one) => one.act === 'rest')) this.waited += dt;
    if (this.waited <= WAIT) return;
    if (this.told) void this.go();
    else this.cancel();
  }

  /** They stay here. Whoever is outside already comes back. */
  cancel(): void {
    this.goal = null;
    this.told = false;
    let behind = 0;
    for (const one of this.group()) {
      if (this.out.includes(one)) {
        one.enter(this.side, behind * one.size);
        behind = BEHIND;
      } else one.stay();
    }
    this.out = [];
  }

  /** Everything stands still, and all of them are put back onto the screen. They set off again afterwards. */
  pause(): void {
    if (this.goal !== null) for (const one of this.out) one.leave(this.side, this.told);
    this.out = [];
  }

  private async go(): Promise<void> {
    if (this.goal === null || this.asks) return;
    this.asks = true;
    const gone = await this.cross(this.goal);
    this.asks = false;
    const { told } = this;
    // The other monitor has them now. This window may live on with an animal that stays here.
    if (gone) Object.assign(this, { goal: null, told: false, out: [] });
    else {
      this.cancel();
      this.told = told;
    }
  }
}
