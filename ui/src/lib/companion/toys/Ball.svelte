<script lang="ts" module>
  // Strands of one winding: arcs side by side that bulge away from the middle, `y` is their distance to it.
  const arc = (y: number): string => `M-46 ${y * 0.7}Q0 ${y * 1.34} 46 ${y * 0.7}`;
  const strands = (from: number, count: number): number[] => Array.from({ length: count }, (_, i) => from + i * 10);

  /** Three windings on top of each other. Together they never look the same from two sides. */
  const WINDINGS = [
    { angle: 14, gaps: strands(-35, 8), cover: '' },
    { angle: 74, gaps: strands(3, 4), cover: `${arc(3)}L46 60H-46Z` },
    { angle: 212, gaps: strands(9, 4), cover: `${arc(9)}L46 60H-46Z` },
  ];
</script>

<script lang="ts">
  // The ball of yarn in the accent colour. The winding turns, the light from above stays.
  interface Props {
    /** The centre on the screen. */
    x: number;
    y: number;
    r: number;
    turn?: number;
    /** Path of the loose end in px, see Ball.thread. */
    thread?: string;
    /** In the air there is no shadow below. */
    air?: boolean;
  }
  let { x, y, r, turn = 0, thread, air = false }: Props = $props();
  const id = $props.id();
  const k = $derived(r / 40);
</script>

<svg class="ball" aria-hidden="true" width={100 * k} height={100 * k} viewBox="-50 -50 100 100" overflow="visible" style:transform="translate({x - 50 * k}px, {y - 50 * k}px)">
  <defs>
    <clipPath id="{id}-ball"><circle r="40" /></clipPath>
    <radialGradient id="{id}-light" gradientUnits="userSpaceOnUse" cx="-10" cy="-20" r="62">
      <stop offset="0" stop-color="#fff" stop-opacity=".42" /><stop offset=".42" stop-color="#fff" stop-opacity="0" />
      <stop offset=".5" stop-color="#241a3a" stop-opacity="0" /><stop offset="1" stop-color="#241a3a" stop-opacity=".46" />
    </radialGradient>
    <radialGradient id="{id}-shadow"><stop offset="0" stop-opacity=".4" /><stop offset="1" stop-opacity="0" /></radialGradient>
  </defs>
  {#if !air}<ellipse cy="40" rx="42" ry="8" fill="url(#{id}-shadow)" />{/if}
  {#if thread}
    <g transform="scale({1 / k})" fill="none" stroke-linecap="round" stroke-linejoin="round">
      <path d={thread} class="rim" stroke-width={10 * k} /><path d={thread} class="yarn" stroke-width={6.4 * k} /><path d={thread} class="shine" stroke-width={1.8 * k} transform="translate(0 {-1.2 * k})" />
    </g>
  {/if}
  <circle class="rim" r="40" stroke-width="4" />
  <circle class="base" r="40" />
  <g clip-path="url(#{id}-ball)">
    <g transform="rotate({turn})">
      {#each WINDINGS as { angle, gaps, cover } (angle)}
        <g transform="rotate({angle})" fill="none">
          {#if cover}<path class="base" d={cover} />{/if}
          {#each gaps as gap (gap)}<path class="shine" d={arc(gap + 4)} stroke-width="3" /><path class="gap" d={arc(gap)} stroke-width="2.4" />{/each}
        </g>
      {/each}
    </g>
    <circle r="40" fill="url(#{id}-light)" />
  </g>
</svg>

<style>
  .ball {
    --dark: color-mix(in srgb, var(--accent), #241a3a 62%);
    position: absolute; left: 0; top: 0; pointer-events: none; will-change: transform;
  }
  .base { fill: var(--accent); }
  .rim { stroke: var(--dark); opacity: 0.7; }
  .yarn { stroke: var(--accent); }
  .gap { stroke: var(--dark); opacity: 0.62; }
  .shine { stroke: #fff; opacity: 0.2; }
</style>
