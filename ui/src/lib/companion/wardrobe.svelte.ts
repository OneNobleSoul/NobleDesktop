// What the animal wears right now: its own things, a hat on holidays, a headset while a game runs.
import { call } from '$lib/ipc';
import { app, enabled } from '$lib/state/app.svelte';
import { live } from '$lib/tools/live';
import type { HeadWear, Wear } from '$lib/types';
import { useMinutes } from '$lib/widgets/data/now.svelte';
import { worn } from './season';

export class Wardrobe {
  private readonly clock = useMinutes();
  /** The start of today. Holidays come and go while the app runs. */
  private readonly today = $derived(new Date(this.clock.ms).setHours(0, 0, 0, 0));
  private playing = $state(false);

  readonly wear = $derived.by<Wear>(() => {
    const { companion, games, appearance } = app.settings;
    return worn(appearance.companion.wear, companion.seasonal, new Date(this.today), this.playing && games.headset && enabled('games'));
  });
  /** What it has put on its head by itself. */
  readonly byItself = $derived.by<HeadWear | undefined>(() => {
    const { head } = this.wear;
    return head === app.settings.appearance.companion.wear.head ? undefined : head;
  });

  constructor() {
    $effect(() => live('games', () => call('games_state'), ({ running }) => (this.playing = running !== null)));
  }
}
