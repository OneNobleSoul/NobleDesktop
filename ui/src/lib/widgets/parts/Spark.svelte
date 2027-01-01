<script lang="ts">
  import { sparkPoints } from '../data/rates';
  interface Props { values: number[]; max: number; color?: string; /** Hangs from the top, for the lower half of a mirrored graph. */ flip?: boolean }
  let { values, max, color = 'var(--accent)', flip = false }: Props = $props();
  /** The first samples already fill the width, a stub in the corner would look broken. */
  const slots = $derived(Math.max(2, values.length));
  const points = $derived(sparkPoints(values, max, slots, flip));
  const base = $derived(flip ? 0 : 100);
</script>

<svg viewBox="0 0 {slots - 1} 100" preserveAspectRatio="none" aria-hidden="true" style:color>
  {#if values.length > 1}
    <polygon points="0,{base} {points} {slots - 1},{base}" />
    <polyline {points} />
  {/if}
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  polygon { fill: currentColor; opacity: 0.2; }
  polyline { fill: none; stroke: currentColor; stroke-width: 2; stroke-linejoin: round; stroke-linecap: round; vector-effect: non-scaling-stroke; }
</style>
