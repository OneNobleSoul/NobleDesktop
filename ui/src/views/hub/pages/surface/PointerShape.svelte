<script lang="ts">
  import type { CursorShape } from '$lib/types';

  interface Props { shape: CursorShape; color: string; size: number }
  let { shape, color, size }: Props = $props();

  const paths: Record<Exclude<CursorShape, 'dot' | 'crosshair' | 'paw' | 'pixel'>, string> = {
    system: 'M6 3v22l6-5 4 9 4-2-4-9h8z',
    arrow: 'M4 3l24 12-11 3-5 11z',
    heart: 'M5 4c5-3 10-1 11 4 3-4 9-4 11 1 2 6-5 12-11 18C10 22 2 14 5 4z',
    star: 'M4 3l10 4 8-5-1 10 8 7-10 2-4 9-5-8-10-1 7-7z',
    blade: 'M3 3l17 11 1 5 7 7-3 3-7-7-5-1z',
  };
  const blocks = ['0 0 1 8', '1 1 1 6', '2 2 1 5', '3 3 1 6', '4 4 1 3', '4 6 1 3', '5 5 1 1'];
</script>

<svg viewBox="0 0 32 32" width={size} height={size} fill={color} aria-hidden="true">
  {#if shape === 'dot'}
    <circle cx="16" cy="16" r="8" />
  {:else if shape === 'crosshair'}
    <path class="lines" d="M16 3v9M16 20v9M3 16h9M20 16h9" stroke={color} /><circle cx="16" cy="16" r="2" class="bare" />
  {:else if shape === 'paw'}
    <ellipse cx="16" cy="21" rx="8" ry="6.5" /><ellipse cx="6" cy="14" rx="3" ry="4" /><ellipse cx="12" cy="8" rx="3" ry="4.2" /><ellipse cx="20" cy="8" rx="3" ry="4.2" /><ellipse cx="26" cy="14" rx="3" ry="4" />
  {:else if shape === 'pixel'}
    <g transform="translate(6 3) scale(3.4)" class="bare">{#each blocks as b (b)}{const [x, y, w, h] = $derived(b.split(' '))}<rect {x} {y} width={w} height={h} />{/each}</g>
  {:else}
    <path d={paths[shape]} />
  {/if}
</svg>

<style>
  svg { overflow: visible; stroke: rgb(255 255 255 / 0.9); stroke-width: 1.6; stroke-linejoin: round; paint-order: stroke; filter: drop-shadow(0 1px 2px rgb(0 0 0 / 0.5)); }
  .lines { stroke-width: 3; stroke-linecap: round; fill: none; }
  .bare { stroke: none; }
</style>
