<script lang="ts">
  import { fileType } from '../data/files';
  interface Props { name: string; folder?: boolean }
  let { name, folder = false }: Props = $props();
  const type = $derived(folder ? '' : fileType(name));
</script>

<svg viewBox="0 0 48 48" aria-hidden="true">
  {#if folder}
    <path class="back" d="M4 13a4 4 0 0 1 4-4h10.5a4 4 0 0 1 2.9 1.2L25 14h15a4 4 0 0 1 4 4v18a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4z" />
    <path class="front" d="M4 21a3 3 0 0 1 3-3h34a3 3 0 0 1 3 3v15a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4z" />
  {:else}
    <path class="sheet" d="M9 8a5 5 0 0 1 5-5h14l11 11v26a5 5 0 0 1-5 5H14a5 5 0 0 1-5-5z" />
    <path class="fold" d="M28 3l11 11h-8a3 3 0 0 1-3-3z" />
    {#if type}
      <text x="24" y="35" textLength={type.length > 3 ? 24 : undefined} lengthAdjust="spacingAndGlyphs">{type}</text>
    {:else}
      <path class="lines" d="M16 24h16M16 30h16M16 36h9" />
    {/if}
  {/if}
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; }
  .back { fill: color-mix(in srgb, var(--accent) 62%, var(--bg)); }
  .front { fill: var(--accent); }
  .sheet { fill: color-mix(in srgb, var(--text) 90%, var(--accent2)); }
  .fold { fill: color-mix(in srgb, var(--text) 55%, var(--accent2)); }
  text { fill: var(--bg); font: 750 11.5px/1 var(--font-display); text-anchor: middle; letter-spacing: -0.01em; }
  .lines { stroke: var(--bg); opacity: 0.45; stroke-width: 2.4; stroke-linecap: round; fill: none; }
</style>
