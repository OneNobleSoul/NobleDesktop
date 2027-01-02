// What focus, water and habits have brought so far. To be created while a component starts.
import { call } from '$lib/ipc';
import { live } from '$lib/tools/live';
import type { RewardsState } from '$lib/types';

/** Ids as in crates/noble-core/src/rewards.rs. They stay hidden until the backend says that they are unlocked. */
const LOCKED_AT_FIRST: ReadonlySet<string> = new Set(['beret', 'tennis', 'propeller', 'pirate', 'mouse', 'medal', 'graduate']);

export class Rewards {
  /** Null until it is known. */
  state = $state.raw<RewardsState | null>(null);
  /** It could not be loaded. */
  failed = $state(false);
  private tries = $state(0);
  /** The next thing to come. Undefined when there is nothing left. */
  readonly next = $derived(this.state?.unlocks.find(({ at }) => at > this.state!.total));
  /** Of the way from the last thing to the next one, 0 to 1. */
  readonly progress = $derived.by(() => {
    if (!this.state || !this.next) return 1;
    const from = this.state.unlocks.findLast(({ at }) => at <= this.state!.total)?.at ?? 0;
    return (this.state.total - from) / (this.next.at - from);
  });
  private readonly unlocked = $derived(new Set(this.state?.unlocks.filter(({ at }) => at <= this.state!.total).map(({ id }) => id)));

  constructor() {
    $effect(() => {
      void this.tries;
      return live('rewards', () => this.load(), (next) => {
        this.failed = false;
        this.state = next;
      });
    });
  }
  /** True for everything that was never locked. */
  isUnlocked(id: string): boolean {
    return !LOCKED_AT_FIRST.has(id) || this.unlocked.has(id);
  }
  reload(): void {
    this.failed = false;
    this.tries++;
  }
  private async load(): Promise<RewardsState> {
    try {
      return await call('rewards_state');
    } catch (e) {
      this.failed = !this.state;
      throw e;
    }
  }
}
