<script lang="ts">
  // A crosshair in the middle of the element around it. One unit of the game is one pixel at 1080p.
  import { draw, type Bar, type Profile } from './crosshair';

  interface Props {
    profile: Profile | null;
    /** Pixels for one of the game. It gets smaller where the crosshair would not fit. */
    zoom?: number;
  }
  let { profile, zoom = 1 }: Props = $props();

  let width = $state(0);
  let height = $state(0);
  const drawing = $derived(profile && draw(profile));
  const reach = $derived(drawing?.reach ?? 1);
  // Whole numbers only, otherwise the lines get different widths.
  const scale = $derived(Math.max(1, Math.min(zoom, Math.floor((Math.min(width, height) * 0.9) / (2 * reach)))));
  const side = $derived(2 * reach * scale);

  const box = (x: number, y: number, w: number, h: number) => `M${x} ${y}h${w}v${h}h${-w}z`;
  const frame = ({ x, y, w, h }: Bar, by: number) => box(x - by, y - by, w + 2 * by, h + 2 * by) + box(x, y, w, h);
</script>

<div bind:clientWidth={width} bind:clientHeight={height} aria-hidden="true">
  {#if drawing}
    <svg width={side} height={side} viewBox="{-reach} {-reach} {2 * reach} {2 * reach}" shape-rendering="crispEdges" style:left="{Math.floor((width - side) / 2)}px" style:top="{Math.floor((height - side) / 2)}px">
      {#if drawing.outline.width}
        {#each drawing.bars as bar, i (i)}<path d={frame(bar, drawing.outline.width)} fill-rule="evenodd" fill-opacity={drawing.outline.opacity} />{/each}
      {/if}
      {#each drawing.bars as { x, y, w, h, opacity }, i (i)}<rect {x} {y} width={w} height={h} fill={drawing.color} fill-opacity={opacity} />{/each}
    </svg>
  {/if}
</div>

<style>
  div { position: absolute; inset: 0; overflow: hidden; }
  svg { position: absolute; display: block; }
</style>
