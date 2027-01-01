<script lang="ts">
  // Glasses in head space, drawn from the places of the eyes. They turn with the face.
  import type { FaceWear } from '../../types';
  import type { Build } from '../rig/builds';
  import type { FaceFrame } from '../rig/face';
  import { num } from '../rig/path';
  import { lensRadius } from './anchors';
  import { CLOTH, edge, GOLD, INK } from './cloth';

  interface Props { kind: FaceWear; f: FaceFrame; build: Build; id: string; glow?: string }
  let { kind, f, build, id, glow }: Props = $props();

  /** All lenses are drawn for a radius of 12. */
  const SHADE = 'M-11.5 -7.5C-8 -9.6 8 -9.6 11.5 -7.5C14 -6.6 13.4 2 10.5 6C7.5 10 -7.5 10 -10.5 6C-13.4 2 -14 -6.6 -11.5 -7.5Z';
  const HEART = 'M0 11.5C-6 7.5 -13.6 2.6 -13.6 -4C-13.6 -11.6 -3.4 -12.6 0 -5.6C3.4 -12.6 13.6 -11.6 13.6 -4C13.6 2.6 6 7.5 0 11.5Z';
  const size = $derived(lensRadius(build) / 12);
  const place = (x: number, wide: number) => `translate(${x} ${f.eyeY}) scale(${num(wide * size * 10) / 10} ${num(size * 10) / 10})`;
  const left = $derived(place(f.eyeLX, f.eyeLW));
  const right = $derived(place(f.eyeRX, f.eyeRW));
  const innerL = $derived(num(f.eyeLX + f.eyeLW * size * 11));
  const innerR = $derived(num(f.eyeRX - f.eyeRW * size * 11));
  const outerL = $derived(num(f.eyeLX - f.eyeLW * size * 11.5));
  const outerR = $derived(num(f.eyeRX + f.eyeRW * size * 11.5));
  const high = $derived(num(f.eyeY - size * 3));
  const bridge = $derived(`M${innerL} ${high}Q${num((innerL + innerR) / 2)} ${high - 4} ${innerR} ${high}`);
  const arms = $derived(`M${outerL} ${high}L${-build.headW - 2} ${high - 4}M${outerR} ${high}L${build.headW + 2} ${high - 4}`);
  const chain = $derived(`M${outerL + 1.5} ${f.eyeY + 5}C${outerL - 5} ${build.headH * 0.5} ${num(outerL - 4 - f.flop * 0.15)} ${build.headH * 0.8} ${outerL + 4} ${build.headH + 7}`);
  const frame = $derived(glow ?? (kind === 'hearts' ? CLOTH.base : INK.line));
</script>

{#snippet shine()}
  <path d="M-7 -1.5Q-6 -6.5 -1.5 -7.5" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" opacity=".75" />
{/snippet}

{#if kind === 'monocle'}
  <g fill="none" clip-path="url(#{id}-skull)">
    <path d={chain} stroke={GOLD.line} stroke-width="2.6" opacity=".55" />
    <path d={chain} stroke={GOLD.top} stroke-width="1.5" stroke-dasharray="2 1" />
  </g>
  <g transform={left}>
    <circle r="12" fill="#fff" fill-opacity=".14" stroke={glow ?? GOLD.line} stroke-width="4" stroke-opacity=".75" />
    <circle r="12" fill="none" stroke={glow ?? GOLD.base} stroke-width="2.4" />
    <path d="M-10.4 -6A12 12 0 0 1 3 -11.6" fill="none" stroke={GOLD.top} stroke-width="1.3" stroke-linecap="round" />
    {@render shine()}
  </g>
{:else}
  <g fill="none" stroke={frame} stroke-linecap="round">
    <path d={arms} stroke-width="2.4" clip-path="url(#{id}-skull)" />
    <path d={bridge} stroke-width="2.4" />
  </g>
  {#each [left, right] as eye, i (i)}
    <g transform={eye}>
      {#if kind === 'glasses'}
        <circle r="12" fill="none" stroke="#fff" stroke-width="4.4" opacity=".3" />
        <circle r="12" fill="#fff" fill-opacity=".16" stroke={frame} stroke-width="2.6" />
        <path d="M-10.4 -6A12 12 0 0 1 3 -11.6" fill="none" stroke="#fff" stroke-width="1" stroke-linecap="round" opacity=".35" />
        {@render shine()}
      {:else if kind === 'sunglasses'}
        <path d={SHADE} fill="url(#{id}-lens)" {...edge(INK, glow)} />
        <path d="M-7.5 2.5L-2.5 -7H1.5L-4.5 5.5Z" fill="#fff" opacity=".3" />
      {:else}
        <path d={HEART} fill={CLOTH.top} fill-opacity=".26" stroke={CLOTH.line} stroke-width="4.4" stroke-opacity=".55" stroke-linejoin="round" />
        <path d={HEART} fill="none" stroke={glow ?? CLOTH.base} stroke-width="2.8" stroke-linejoin="round" />
        <path d="M-10.4 -3.4Q-10.4 -7.2 -7 -8" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" opacity=".8" />
      {/if}
    </g>
  {/each}
  {#if kind === 'sunglasses'}
    <linearGradient id="{id}-lens" gradientUnits="userSpaceOnUse" x1="0" y1="-10" x2="0" y2="10"><stop offset="0" stop-color="#16151d" /><stop offset="1" stop-color="#4b4a60" /></linearGradient>
  {/if}
{/if}
