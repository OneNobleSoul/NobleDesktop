<script lang="ts">
  // The animal with everything it wears, and in its bed when it lies down.
  import Bed, { bedLift } from '$lib/companion/Bed.svelte';
  import Companion from '$lib/companion/Companion.svelte';
  import type { Pose } from '$lib/companion/skins';
  import type { CompanionBed, Wear } from '$lib/types';

  interface Props { skin: string; wear: Wear; size: number; pose?: Pose; bed?: CompanionBed; gaze?: { x: number; y: number }; animated?: boolean }
  let { skin, wear, size, pose = 'sit', bed = 'none', gaze, animated = false }: Props = $props();
  const lift = $derived((bedLift(bed) / 200) * size);
</script>

<span style:width="{size}px" style:height="{size}px">
  {#if bed !== 'none'}<Bed kind={bed} {size} layer="back" />{/if}
  <i style:transform="translateY({-lift}px)"><Companion {skin} {wear} {pose} {size} {gaze} {animated} /></i>
  {#if bed !== 'none'}<Bed kind={bed} {size} layer="front" />{/if}
</span>

<style>
  span { display: grid; }
  span > :global(*) { grid-area: 1 / 1; }
  i :global(svg) { display: block; }
</style>
