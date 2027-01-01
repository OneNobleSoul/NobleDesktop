<script lang="ts">
  // Progress ring. The content sits in the middle.
  import type { Snippet } from 'svelte';
  interface Props { value: number; width?: number; color?: string; label?: string; children?: Snippet }
  let { value, width = 9, color = 'var(--accent)', label, children }: Props = $props();
  const part = $derived(Math.max(0, Math.min(1, value)));
  const r = $derived(50 - width / 2);
</script>

<div class="ring">
  <svg viewBox="0 0 100 100" role={label ? 'img' : undefined} aria-label={label} aria-hidden={label ? undefined : 'true'}>
    <circle class="track" cx="50" cy="50" {r} stroke-width={width} />
    {#if part > 0.002}
      <circle class="value" cx="50" cy="50" {r} stroke-width={width} stroke={color} pathLength="100" stroke-dasharray="{part * 100} 100" />
    {/if}
  </svg>
  <div>{@render children?.()}</div>
</div>

<style>
  .ring { position: relative; aspect-ratio: 1; container-type: size; }
  svg { display: block; width: 100%; height: 100%; transform: rotate(-90deg); }
  circle { fill: none; }
  .track { stroke: rgb(var(--text-rgb) / 0.12); }
  .value { stroke-linecap: round; transition: stroke-dasharray 0.4s var(--ease); }
  div > div { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; text-align: center; }
</style>
