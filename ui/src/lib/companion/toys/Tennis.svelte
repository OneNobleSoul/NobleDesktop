<script lang="ts">
  // A tennis ball, drawn like the ball of yarn: seam and felt turn, the light from above stays.
  interface Props {
    /** The centre on the screen. */
    x: number;
    y: number;
    r: number;
    turn?: number;
    /** In the air there is no shadow below. */
    air?: boolean;
  }
  let { x, y, r, turn = 0, air = false }: Props = $props();
  const id = $props.id();
  const k = $derived(r / 40);

  const SEAM = 'M-34 -27C-7 -19 -7 19 -34 27M34 -27C7 -19 7 19 34 27';
  const FELT = 'M-4 -31l5 2M-15 -25l4 4M9 -23l-5 3M1 -13l5 -2M-6 -5l4 3M4 4l-5 1M-3 15l5 2M9 24l-4 3M-13 26l5 -2M-1 33l5 -1M-29 -6l2 5M-33 6l4 2M29 -7l-2 5M33 5l-4 3';
</script>

<svg class="ball" aria-hidden="true" width={100 * k} height={100 * k} viewBox="-50 -50 100 100" overflow="visible" style:transform="translate({x - 50 * k}px, {y - 50 * k}px)">
  <defs>
    <clipPath id="{id}-ball"><circle r="40" /></clipPath>
    <radialGradient id="{id}-light" gradientUnits="userSpaceOnUse" cx="-10" cy="-20" r="62">
      <stop offset="0" stop-color="#fff" stop-opacity=".5" /><stop offset=".42" stop-color="#fff" stop-opacity="0" />
      <stop offset=".5" stop-color="#3d5212" stop-opacity="0" /><stop offset="1" stop-color="#3d5212" stop-opacity=".6" />
    </radialGradient>
    <radialGradient id="{id}-shadow"><stop offset="0" stop-opacity=".4" /><stop offset="1" stop-opacity="0" /></radialGradient>
  </defs>
  {#if !air}<ellipse cy="40" rx="42" ry="8" fill="url(#{id}-shadow)" />{/if}
  <circle r="40" stroke="#4c5f1c" stroke-width="4" opacity=".7" />
  <circle r="40" fill="#d3ea45" />
  <g clip-path="url(#{id}-ball)">
    <g transform="rotate({turn})" fill="none" stroke-linecap="round">
      <path d={FELT} stroke="#f1fb9c" stroke-width="2.4" opacity=".8" />
      <path d={SEAM} stroke="#8ba32a" stroke-width="8.5" opacity=".7" /><path d={SEAM} stroke="#fdfef4" stroke-width="5.4" />
    </g>
    <circle r="40" fill="url(#{id}-light)" />
  </g>
</svg>

<style>
  .ball { position: absolute; left: 0; top: 0; pointer-events: none; will-change: transform; }
</style>
