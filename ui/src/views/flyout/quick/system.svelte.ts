// Radios and brightness as the PC reports them. Windows has no event for them, so an open panel asks.
import { untrack } from 'svelte';
import { attempt } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import type { QuickState, RadioKind } from '$lib/types';

const POLL_MS = 3000;
const NOTHING: QuickState = { wifi: { available: false, on: false, name: '' }, bluetooth: { available: false, on: false }, brightness: { available: false, level: 0 } };

/** Shown at once when the panel opens again. */
let last: QuickState | undefined;

export class System {
  #state = $state.raw(last);
  /** Switches on their way. Older answers must not flip them back meanwhile. */
  #wanted = $state<Partial<Record<RadioKind, boolean>>>({});
  #asked = 0;
  /** Number of the newest answer on show. */
  #shown = 0;
  #refused = false;

  get known(): boolean {
    return this.#state !== undefined;
  }
  get wifi(): QuickState['wifi'] {
    return this.#radio('wifi');
  }
  get bluetooth(): QuickState['bluetooth'] {
    return this.#radio('bluetooth');
  }
  get brightness(): QuickState['brightness'] {
    return (this.#state ?? NOTHING).brightness;
  }
  busy = (kind: RadioKind): boolean => this.#wanted[kind] !== undefined;

  #radio<K extends RadioKind>(kind: K): QuickState[K] {
    const radio = (this.#state ?? NOTHING)[kind];
    return { ...radio, on: this.#wanted[kind] ?? radio.on };
  }

  async refresh(): Promise<void> {
    const asked = ++this.#asked;
    const load = () => call('quick_state');
    // The first failure is reported. Later ones keep what is known.
    const next = await (this.#state ? load().catch(() => undefined) : attempt(load));
    if (asked < this.#shown) return;
    this.#shown = asked;
    this.#state = last = next ?? this.#state ?? NOTHING;
  }

  /** One switch at a time. A click in the meantime only changes what the running one goes on with. */
  async switchRadio(kind: RadioKind, on: boolean): Promise<void> {
    const running = this.busy(kind);
    this.#wanted[kind] = on;
    if (running) return;
    for (let next = on; ; next = this.#wanted[kind]!) {
      await attempt(() => call('radio_set', { kind, on: next }));
      await this.refresh();
      if (this.#wanted[kind] === next) break;
    }
    delete this.#wanted[kind];
  }

  async setBrightness(level: number): Promise<void> {
    if (this.#state) this.#state = last = { ...this.#state, brightness: { available: true, level } };
    const save = () => call('brightness_set', { level }).then(() => true);
    // A slider sends many values, and one message is enough for all of them.
    this.#refused = !(await (this.#refused ? save().catch(() => false) : attempt(save)));
  }

  watch(): () => void {
    // An effect that starts this must not start again with every answer.
    untrack(() => void this.refresh());
    const timer = setInterval(() => !document.hidden && void this.refresh(), POLL_MS);
    return () => {
      clearInterval(timer);
      // What is still on its way arrives too late.
      this.#shown = ++this.#asked;
    };
  }
}
