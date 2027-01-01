<script lang="ts">
  // A treat with its bitten side. The bites cut through the whole drawing and show the inside.
  import { tones } from '../rig/colors';
  import type { TreatKind } from './treat';
  import { biteEdge, bitesOf, bittenAt, TREAT_ART } from './treat-art';

  interface Props {
    kind: TreatKind;
    /** The centre on the screen. */
    x: number;
    y: number;
    /** Height of the animal in px. */
    size: number;
    turn?: number;
    /** 0 whole, 1 nothing left. */
    eaten?: number;
    /** The bitten side, -1 left and 1 right. */
    side?: -1 | 1;
    /** In the air there is no shadow below. */
    air?: boolean;
  }
  let { kind, x, y, size, turn = 0, eaten = 0, side = 1, air = false }: Props = $props();
  const id = $props.id();
  const art = $derived(TREAT_ART[kind]);
  const colors = $derived([...new Set(art.layers.flatMap((l) => l.ramp ?? []))]);
  const ramps = $derived(colors.map(tones));
  const bites = $derived(bitesOf(eaten));
  const end = $derived(bittenAt(art, bites, side));
  const edge = $derived(bites > 0 ? biteEdge(end, bites) : undefined);
  const k = $derived(size / 200);
  /** The shadow ends with the treat. */
  const middle = $derived((end + (side > 0 ? art.ends[0] : -art.ends[1])) / 2);
</script>

{#if eaten < 1}
  <svg class="treat" aria-hidden="true" width={100 * k} height={100 * k} viewBox="-50 -50 100 100" overflow="visible" style:transform="translate({x - 50 * k}px, {y - 50 * k}px)">
    <defs>
      {#each ramps as t, i (i)}
        <linearGradient id="{id}-{i}" gradientUnits="userSpaceOnUse" x1="0" y1="-18" x2="0" y2="18"><stop offset="0" stop-color={t.top} /><stop offset=".55" stop-color={t.base} /><stop offset="1" stop-color={t.low} /></linearGradient>
      {/each}
      <radialGradient id="{id}-shadow"><stop offset="0" stop-opacity=".4" /><stop offset="1" stop-opacity="0" /></radialGradient>
      <clipPath id="{id}-shape"><path d={art.shape} /></clipPath>
      {#if edge}<clipPath id="{id}-rest"><path d="{edge}H-60V-40Z" transform="scale({side} 1)" /></clipPath><clipPath id="{id}-flesh"><path d={art.flesh} transform="scale({side} 1)" /></clipPath>{/if}
    </defs>
    {#if !air}<ellipse cx={side * middle} cy="18" rx={end - middle + 5} ry="5" fill="url(#{id}-shadow)" />{/if}
    <g transform="rotate({turn})">
      <g clip-path={edge && `url(#${id}-rest)`}>
        <path d={art.shape} fill={art.contour} stroke={art.contour} stroke-width="2.8" stroke-linejoin="round" opacity=".7" />
        <g clip-path="url(#{id}-shape)" stroke-linecap="round" fill="none">
          {#each art.layers as l, i (i)}
            <path d={l.d} fill={l.ramp ? `url(#${id}-${colors.indexOf(l.ramp)})` : l.fill} stroke={l.line} stroke-width={l.width} opacity={l.opacity} />
          {/each}
          {#if edge}
            <g transform="scale({side} 1)">
              <path d={edge} clip-path="url(#{id}-flesh)" stroke={art.inside} stroke-width="7" /><path d={edge} stroke={art.contour} stroke-width="2.4" opacity=".7" />
            </g>
          {/if}
        </g>
      </g>
      {#if edge}
        <g transform="scale({side} 1)" fill={art.inside} stroke={art.contour} stroke-width=".8" stroke-opacity=".6"><circle cx={end + 5} cy="16.6" r="1.7" /><circle cx={end + 10.5} cy="17.3" r="1.2" /><circle cx={end + 1.5} cy="18.4" r="1.1" /></g>
      {/if}
    </g>
  </svg>
{/if}

<style>
  .treat { position: absolute; left: 0; top: 0; pointer-events: none; will-change: transform; }
</style>
