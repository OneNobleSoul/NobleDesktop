<script lang="ts">
  // The animal in the hand of the user while it is still at home on the monitor it comes from. Always in the
  // overlay, because a monitor may have no den.
  import Companion from '$lib/companion/Companion.svelte';
  import { on } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import type { Wear } from '$lib/types';
  import { BASE_SIZE, PAWS } from './place';

  let { wear }: { wear: Wear } = $props();
  let at = $state.raw<{ x: number; y: number } | null>(null);
  const look = $derived(app.settings.appearance.companion);
  const size = $derived(Math.round(BASE_SIZE * look.size));
  $effect(() => on('companion:carry', (now) => (at = now)));
</script>

{#if at}
  <div style:transform="translate({at.x - size / 2}px, {at.y - size * PAWS}px)">
    <Companion skin={look.skin} {wear} pose="hang" {size} />
  </div>
{/if}

<style>
  div { position: absolute; left: 0; top: 0; will-change: transform; }
  div :global(svg) { display: block; }
</style>
