<script lang="ts">
  // The toy that was chosen, with what Ball.drawn says.
  import Ball from './Ball.svelte';
  import type { DrawnToy } from './ball';
  import Mouse from './Mouse.svelte';
  import Tennis from './Tennis.svelte';

  let { kind, x, y, r, turn, air, thread, side, key }: DrawnToy = $props();
</script>

{#if kind === 'tennis'}<Tennis {x} {y} {r} {turn} {air} />
{:else if kind === 'mouse'}<Mouse {x} {y} {r} {turn} {air} {side} {key} />
{:else}<Ball {x} {y} {r} {turn} {air} {thread} />{/if}
