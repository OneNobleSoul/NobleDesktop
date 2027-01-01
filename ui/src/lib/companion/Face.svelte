<script lang="ts">
  import type { Wear } from '../types';
  import type { Coat } from './coats';
  import type { Build } from './rig/builds';
  import type { FaceFrame } from './rig/face';
  import type { Paint } from './rig/paint';
  import FaceWear from './wear/FaceWear.svelte';
  import HeadWear from './wear/HeadWear.svelte';

  interface Props { f: FaceFrame; coat: Coat; build: Build; paint: Paint; id: string; wear?: Wear }
  let { f, coat, build, paint, id, wear }: Props = $props();
  const bare = $derived(coat.finish === 'bare');
  const eye = $derived(build.eye);
  // A yawn opens the mouth to the sides as well.
  const gape = $derived(1 + Math.max(0, f.mouth - 1) * 0.9);
  const glow = $derived(paint.neon ? `url(#${id}-neon)` : undefined);
  const stroke = $derived(glow ?? 'none');
  const hat = $derived(wear && wear.head !== 'none' ? wear.head : undefined);
</script>

{#snippet marks(list: Coat['face'])}
  {#each list ?? [] as m, i (i)}
    {#if m.line}
      <path d={m.d} fill="none" stroke={m.color} stroke-width={m.line} stroke-linecap="round" opacity={m.opacity} />
    {:else}
      <path d={m.d} fill={m.soft ? `url(#${id}-mask)` : m.color} opacity={m.opacity} />
    {/if}
  {/each}
{/snippet}

{#snippet ear(transform: string, color: string)}
  <g {transform}>
    <path d={build.ear.path} fill={color} {stroke} stroke-width="2" />
    <path d={build.ear.inner} fill={coat.inner} opacity={paint.neon ? 0.5 : 0.9} />
  </g>
{/snippet}

{#snippet oneEye(transform: string, side: string)}
  <g {transform}>
    {#if f.open}
      <clipPath id="{id}-{side}"><path d={f.eye} /></clipPath>
      <path d={f.eye} fill="url(#{id}-iris)" />
      <g clip-path="url(#{id}-{side})">
        <ellipse cx={f.pupilX} cy={f.pupilY} rx={f.pupilW} ry={f.pupilH} fill={paint.pupil} />
        <path d={f.lid} fill="none" stroke="#0d0b14" stroke-width="6" opacity=".28" />
        <circle cx={f.pupilX - eye.rx * 0.2} cy={f.pupilY - eye.ry * 0.36} r={eye.rx * 0.29} fill="#fff" />
        <circle cx={f.pupilX + eye.rx * 0.28} cy={f.pupilY + eye.ry * 0.36} r={eye.rx * 0.13} fill="#fff" opacity=".75" />
      </g>
    {/if}
    <path d={f.lid} fill="none" stroke={paint.line} stroke-width={f.open ? 1.9 : 2.6} stroke-linecap="round" />
  </g>
{/snippet}

<g transform={f.headT}>
  {#if hat}<HeadWear kind={hat} {f} {id} {glow} layer="back" />{/if}
  {@render ear(f.earRT, paint.ears[1])}
  {@render ear(f.earLT, paint.ears[0])}
  <path d={f.head} fill="url(#{id}-head)" {stroke} stroke-width="2" />
  <clipPath id="{id}-skull"><path d={f.head} />{#if f.snout}<path d={f.snout} />{/if}</clipPath>
  {#if f.snout}<path d={f.snout} fill="url(#{id}-head)" />{/if}
  <g clip-path="url(#{id}-skull)">
    <ellipse cx="-4" cy="-24" rx="30" ry="15" fill="url(#{id}-shine)" opacity={bare ? 0.6 : 0.32} />
    {#if coat.crown}<g transform={f.crownT}>{@render marks(coat.crown)}</g>{/if}
    {#if coat.face}<g transform={f.faceT}>{@render marks(coat.face)}</g>{/if}
    {#if f.blush > 0.05}
      <g transform={f.faceT} fill="url(#{id}-blush)" opacity={f.blush}><ellipse cx={-eye.x - 9} cy={eye.y + 12} rx="9" ry="6" /><ellipse cx={eye.x + 9} cy={eye.y + 12} rx="9" ry="6" /></g>
    {/if}
  </g>
  {@render oneEye(f.eyeLT, 'el')}
  {@render oneEye(f.eyeRT, 'er')}
  {#if wear && wear.face !== 'none'}<FaceWear kind={wear.face} {f} {build} {id} {glow} />{/if}
  <g transform={f.noseT}>
    {#if build.whiskers > 0 && !bare}
      <path d="M-14 1Q-27 -3 -40 -3M-14 4Q-27 4 -39 8M14 1Q27 -3 40 -3M14 4Q27 4 39 8" transform={f.whiskerT} fill="none" stroke={paint.whisker} stroke-width=".9" stroke-linecap="round" opacity=".5" />
    {/if}
    {#if f.mouth > 0.15}
      <path d="M-5.4 5Q0 6.4 5.4 5Q5 {6 + f.mouth * 9} 0 {6 + f.mouth * 10}Q-5 {6 + f.mouth * 9} -5.4 5Z" fill="#6b2433" transform="scale({gape} 1)" />
    {/if}
    {#if f.tongue > 0.1}
      <path d="M-3 {5 + f.mouth * 3}Q0 {4 + f.mouth * 3} 3 {5 + f.mouth * 3}Q3.4 {7 + f.tongue * 6} 0 {8 + f.tongue * 6}Q-3.4 {7 + f.tongue * 6} -3 {5 + f.mouth * 3}Z" fill="#ef8b95" transform="scale({gape} 1)" />
    {/if}
    {#if gape > 1.3 && !build.hops}<path d="M-7.4 5.2L-5.7 10L-3.8 5.6ZM7.4 5.2L5.7 10L3.8 5.6Z" fill="#fff" />{/if}
    <path d="M-3.9 -1.5Q0 -2.9 3.9 -1.5Q3.4 1.5 0 2.9Q-3.4 1.5 -3.9 -1.5Z" fill={coat.nose} />
    <path d="M0 2.7V4.6M0 4.6Q-2.8 8.4 -6.8 5.8M0 4.6Q2.8 8.4 6.8 5.8" fill="none" stroke={paint.line} stroke-width="1.5" stroke-linecap="round" opacity=".8" />
  </g>
  {#if hat}<HeadWear kind={hat} {f} {id} {glow} layer="front" />{/if}
</g>
