<script lang="ts">
  // The animal in the hand of the user while it is still at home on the monitor it comes from. Always in the
  // overlay, because a monitor may have no den.
  import Companion from '$lib/companion/Companion.svelte';
  import { on } from '$lib/ipc';
  import type { Companion as Look, Wear, Who } from '$lib/types';
  import { BASE_SIZE, PAWS } from './place';

  interface Props {
    looks: Record<Who, Look>;
    wear: Record<Who, Wear>;
    /** Who is on this monitor already. */
    here: readonly Who[];
  }
  let { looks, wear, here }: Props = $props();
  let at = $state.raw<{ x: number; y: number; who?: Who } | null>(null);
  const who = $derived(at?.who ?? 'first');
  const size = $derived(Math.round(BASE_SIZE * looks[who].size));
  // Once it was put down here there is nothing left to carry.
  $effect(() => on('companion:carry', (now) => (at = now && here.includes(now.who ?? 'first') ? null : now)));
  $effect(() => {
    if (here.includes(who)) at = null;
  });
</script>

{#if at && !here.includes(who)}
  <div style:transform="translate({at.x - size / 2}px, {at.y - size * PAWS}px)">
    <Companion skin={looks[who].skin} wear={wear[who]} pose="hang" {size} />
  </div>
{/if}

<style>
  div { position: absolute; left: 0; top: 0; will-change: transform; }
  div :global(svg) { display: block; }
</style>
