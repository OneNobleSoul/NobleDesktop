<script lang="ts">
  // Everything the animal plays with. The toys change on every frame, so their numbers are handed over by hand.
  import { untrack } from 'svelte';
  import type { Ball, DrawnToy } from '$lib/companion/toys/ball';
  import Laser from '$lib/companion/toys/Laser.svelte';
  import Plaything from '$lib/companion/toys/Plaything.svelte';
  import type { Treat } from '$lib/companion/toys/treat';
  import TreatView from '$lib/companion/toys/Treat.svelte';

  interface Props { size: number; laser: boolean }
  let { size, laser }: Props = $props();

  type Drawn = Pick<Treat, 'kind' | 'x' | 'y' | 'turn' | 'eaten' | 'side' | 'air'>;
  let ball = $state.raw<DrawnToy>();
  let treats = $state.raw<readonly Drawn[]>([]);
  let dot = $state.raw<{ x: number; y: number }>();

  export function show(b: Ball | null, list: readonly Treat[]): void {
    // An effect that draws must not depend on what it has drawn, or it would run again and again.
    const before = untrack(() => treats.length);
    ball = b?.drawn;
    if (list.length + before > 0) treats = list.map((t) => ({ kind: t.kind, x: t.drawX, y: t.drawY, turn: t.turn, eaten: t.eaten, side: t.side, air: t.air }));
  }
  /** The mouse. Negative values mean that it is on another monitor. */
  export function point(x: number, y: number): void {
    dot = x < 0 || y < 0 ? undefined : { x, y };
  }
  $effect(() => {
    if (!laser) dot = undefined;
  });
</script>

{#each treats as treat, i (i)}<TreatView {...treat} {size} />{/each}
{#if ball}<Plaything {...ball} />{/if}
{#if laser && dot}<Laser {...dot} {size} />{/if}
