<script lang="ts">
  import Glass from '$lib/glass/Glass.svelte';
  import type { BoardPaper } from '$lib/types';
  import type { Size, View } from './geometry';
  import { gridStep, type PaperStyle } from './ink';

  interface Props { paper: BoardPaper; style: PaperStyle; view: View; size: Size }
  let { paper, style, view, size }: Props = $props();

  const step = $derived(gridStep(view.zoom) * view.zoom);
  /** A dot sits in the middle of its tile, a line at the edge. */
  const inset = $derived(style.pattern?.kind === 'dots' ? step / 2 : 0);
  // Position of the middle of the board, so the pattern moves along with it.
  const at = $derived(`${size.w / 2 - view.x * view.zoom - inset}px ${size.h / 2 - view.y * view.zoom - inset}px`);
</script>

{#if paper === 'glass'}
  <div class="paper glass" aria-hidden="true"><Glass material="frostedGlass" radius={0}><span></span></Glass></div>
{:else}
  <div class={['paper', style.pattern?.kind]} aria-hidden="true" style:background-color={style.background} style:--c={style.pattern?.color} style:--step="{step}px" style:--at={at}></div>
{/if}

<style>
  .paper { position: absolute; inset: 0; }
  .glass > :global(.glass) { height: 100%; box-shadow: none; }
  .glass > :global(.glass > .rim) { display: none; }
  .dots { background-image: radial-gradient(circle, color-mix(in srgb, var(--c) 24%, transparent) 1.1px, transparent 1.6px); background-size: var(--step) var(--step); background-position: var(--at); }
  .lines {
    --thin: color-mix(in srgb, var(--c) 9%, transparent);
    --thick: color-mix(in srgb, var(--c) 14%, transparent);
    background-image:
      linear-gradient(var(--thick) 1px, transparent 1px), linear-gradient(90deg, var(--thick) 1px, transparent 1px),
      linear-gradient(var(--thin) 1px, transparent 1px), linear-gradient(90deg, var(--thin) 1px, transparent 1px);
    background-size: calc(5 * var(--step)) calc(5 * var(--step)), calc(5 * var(--step)) calc(5 * var(--step)), var(--step) var(--step), var(--step) var(--step);
    background-position: var(--at);
  }
</style>
