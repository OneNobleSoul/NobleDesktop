// What focus, water and habits have brought so far. To be created while a component starts.
import { call } from '$lib/ipc';
import { live } from '$lib/tools/live';
import type { RewardsState } from '$lib/types';

/** Ids as in crates/noble-core/src/rewards.rs. They stay hidden until the backend says that they are unlocked. */
const LOCKED_AT_FIRST: ReadonlySet<string> = new Set(['beret', 'tennis', 'propeller', 'pirate', 'mouse', 'medal', 'graduate']);

export class Rewards {
  /** Null until it is known. */
  state = $state.raw<RewardsState | null>(null);
  /** The next thing to come. Undefined when there is nothing left. */
  readonly next = $derived(this.state?.unlocks.find(({ at }) => at > this.state!.total));
  private readonly unlocked = $derived(new Set(this.state?.unlocks.filter(({ at }) => at <= this.state!.total).map(({ id }) => id)));

  constructor() {
    $effect(() => live('rewards', () => call('rewards_state'), (next) => (this.state = next)));
  }
  /** True for everything that was never locked. */
  isUnlocked(id: string): boolean {
    return !LOCKED_AT_FIRST.has(id) || this.unlocked.has(id);
  }
}
