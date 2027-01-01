<script lang="ts">
  // Layers from back to front: rim, tail, far legs, body, near legs, markings, head.
  import type { Wear } from '../types';
  import type { Coat } from './coats';
  import Face from './Face.svelte';
  import type { Build } from './rig/builds';
  import type { Frame } from './rig/frame';
  import type { Paint, Ramp } from './rig/paint';
  import NeckWear from './wear/NeckWear.svelte';

  interface Props { f: Frame; coat: Coat; build: Build; paint: Paint; id: string; wear?: Wear }
  let { f, coat, build, paint, id, wear }: Props = $props();

  const RUFF = 'M-17 -13C-21 -3 -19 6 -15 13L-10 8L-7 17L-2.5 10L2 19L5 10L10 15L11 6L16 8C20 0 19 -9 15 -14Z';
  const TUFT = 'M-7 -11C0 -9 5 -5 9 1L3 1.5L6 8L-0.5 7L-1.5 12L-9 9Z';
  const fur = $derived(`url(#${id}-fur)`);
  const contour = $derived(`url(#${id}-${paint.neon ? 'neon' : 'contour'})`);
  const ghost = $derived(coat.finish === 'ghost');
  const bodyMarks = $derived(coat.patches || coat.stripes || coat.rosettes || f.stars);
</script>

{#snippet stops(ramp: Ramp)}
  {#each ramp as [offset, color] (offset)}<stop {offset} stop-color={color} />{/each}
{/snippet}

{#snippet silhouette()}
  <path d={f.tail} /><path d={f.legF} /><path d={f.armF} /><path d={f.body} /><path d={f.legN} /><path d={f.armN} />
  {#if f.ruffT}<path d={RUFF} transform={f.ruffT} />{/if}
  <g transform={f.headT}>
    <path d={build.ear.path} transform={f.earLT} /><path d={build.ear.path} transform={f.earRT} /><path d={f.head} />
    {#if f.snout}<path d={f.snout} />{/if}
    {#if coat.fluff}<path d={TUFT} transform={f.tuftLT} /><path d={TUFT} transform={f.tuftRT} />{/if}
  </g>
{/snippet}

{#snippet tail()}
  <path d={f.tail} fill="url(#{id}-tail)" />
  {#if coat.rings}<path d={f.tailRings} fill="none" stroke={coat.rings} stroke-width="4.6" />{/if}
  {#if coat.tip}<path d={f.tailTip} fill={coat.tip} />{/if}
{/snippet}

{#snippet tailAround()}
  {@render around(f.tail)}
  {@render tail()}
{/snippet}

{#snippet marks(clip: string, rumpOnly = false)}
  {#if bodyMarks}
    <g clip-path="url(#{id}-{clip})">
      {#each coat.patches ?? [] as p, i (i)}{#if !rumpOnly || p.u < 0.4}<path d={f.patches[i]} fill={p.color} />{/if}{/each}
      {#if coat.stripes}<path d={f.stripes} fill={coat.stripes} opacity=".85" />{/if}
      {#if coat.rosettes}<path d={f.rings} fill={coat.rosettes[0]} opacity=".9" /><path d={f.cores} fill={coat.rosettes[1]} />{/if}
      {#if f.stars}
        <ellipse cx={f.shadowX - 22} cy="-46" rx="30" ry="24" fill="url(#{id}-nebula)" /><ellipse cx={f.shadowX + 26} cy="-34" rx="24" ry="20" fill="url(#{id}-nebula)" opacity=".6" />
        <path d={f.stars} fill="#fff" opacity=".95" />
      {/if}
    </g>
  {/if}
{/snippet}

{#snippet around(d: string)}
  <path {d} fill="none" stroke={paint.neon ? contour : paint.line} stroke-width={paint.neon ? 4 : 2.8} opacity={paint.neon ? 1 : 0.45} />
{/snippet}

{#snippet nearArm()}
  <path d={f.armN} fill={fur} />
  {#if coat.stripes || coat.rosettes}<path d={f.bands} fill="none" stroke={coat.stripes ?? coat.rosettes?.[0]} stroke-width="3.4" stroke-linecap="round" opacity=".85" />{/if}
  {#if coat.socks}<path d={f.sockArmN} fill={paint.socks} />{/if}
{/snippet}

<defs>
  <linearGradient id="{id}-fur" gradientUnits="userSpaceOnUse" x1="0" y1="-112" x2="0" y2="0">{@render stops(paint.body)}</linearGradient>
  <linearGradient id="{id}-tail" gradientUnits="userSpaceOnUse" x1="0" y1="-112" x2="0" y2="0">{@render stops(paint.tail)}</linearGradient>
  <linearGradient id="{id}-head" gradientUnits="userSpaceOnUse" x1="0" y1="-32" x2="0" y2="32">{@render stops(paint.head)}</linearGradient>
  <linearGradient id="{id}-iris" gradientUnits="userSpaceOnUse" x1="0" y1={-build.eye.ry} x2="0" y2={build.eye.ry}><stop offset="0" stop-color={coat.iris[1]} /><stop offset="1" stop-color={coat.iris[0]} /></linearGradient>
  <linearGradient id="{id}-contour" gradientUnits="userSpaceOnUse" x1="0" y1="-58" x2="0" y2="-32"><stop offset="0" stop-color={paint.line} stop-opacity="0" /><stop offset="1" stop-color={paint.line} /></linearGradient>
  <radialGradient id="{id}-shadow"><stop offset="0" stop-color="#000" stop-opacity=".4" /><stop offset="1" stop-color="#000" stop-opacity="0" /></radialGradient>
  <radialGradient id="{id}-shade"><stop offset="0" stop-color={paint.line} stop-opacity=".5" /><stop offset="1" stop-color={paint.line} stop-opacity="0" /></radialGradient>
  <radialGradient id="{id}-shine"><stop offset="0" stop-color="#fff" stop-opacity=".55" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></radialGradient>
  <radialGradient id="{id}-blush"><stop offset="0" stop-color="#ff7d8f" stop-opacity=".6" /><stop offset="1" stop-color="#ff7d8f" stop-opacity="0" /></radialGradient>
  {#if coat.finish === 'neon'}
    <linearGradient id="{id}-neon" gradientUnits="userSpaceOnUse" x1="-60" y1="-120" x2="60" y2="0"><stop offset="0" stop-color="#38f2ff" /><stop offset="1" stop-color="#ff4fd8" /></linearGradient>
  {/if}
  {#if coat.finish === 'galaxy'}
    <radialGradient id="{id}-nebula"><stop offset="0" stop-color="#ff7ac8" stop-opacity=".62" /><stop offset=".5" stop-color="#c35ee0" stop-opacity=".3" /><stop offset="1" stop-color="#7a4bff" stop-opacity="0" /></radialGradient>
  {/if}
  {#each coat.face ?? [] as m (m.d)}
    {#if m.soft}<radialGradient id="{id}-mask"><stop offset=".42" stop-color={m.color} /><stop offset=".72" stop-color={m.color} stop-opacity=".62" /><stop offset="1" stop-color={m.color} stop-opacity="0" /></radialGradient>{/if}
  {/each}
  {#if ghost}
    <linearGradient id="{id}-fade" gradientUnits="userSpaceOnUse" x1="0" y1="-70" x2="0" y2="2"><stop offset="0" stop-color="#fff" /><stop offset="1" stop-color="#fff" stop-opacity=".12" /></linearGradient>
    <mask id="{id}-mist" maskUnits="userSpaceOnUse" x="-140" y="-240" width="280" height="260"><rect x="-140" y="-240" width="280" height="260" fill="url(#{id}-fade)" /></mask>
  {/if}
  <clipPath id="{id}-trunk"><path d={f.body} /><path d={f.legN} /></clipPath>
</defs>

<ellipse cx={f.shadowX} cy="0" rx={f.shadowW} ry="7" fill="url(#{id}-shadow)" opacity={f.shadowO * (ghost ? 0.35 : 1)} />
<g transform={f.whole} mask={ghost ? `url(#${id}-mist)` : undefined} opacity={ghost ? 0.8 : undefined}>
  {#if paint.neon}
    <g fill="none" stroke={contour} stroke-linejoin="round"><g stroke-width="13" opacity=".12">{@render silhouette()}</g><g stroke-width="8" opacity=".25">{@render silhouette()}</g><g stroke-width="4">{@render silhouette()}</g></g>
  {:else}
    {#if ghost}
      <g fill="none" stroke={coat.rim} stroke-linejoin="round"><g stroke-width="17" opacity=".12">{@render silhouette()}</g><g stroke-width="9" opacity=".2">{@render silhouette()}</g></g>
    {/if}
    <g fill={coat.rim} stroke={coat.rim} stroke-width="2.6" stroke-linejoin="round" opacity={ghost ? 0.9 : 0.68}>{@render silhouette()}</g>
  {/if}
  {#if !f.tailFront}{@render tail()}{/if}
  <path d={f.legF} fill={paint.far} /><path d={f.armF} fill={paint.far} />
  {#if coat.socks}<path d={f.sockLegF} fill={paint.socksFar} /><path d={f.sockArmF} fill={paint.socksFar} />{/if}
  <path d={f.body} fill={fur} />
  <g clip-path="url(#{id}-trunk)">
    {#if coat.belly}<path d={f.belly} fill={paint.belly} />{/if}
    <ellipse cx={f.neckX} cy={f.neckY} rx="32" ry="15" fill="url(#{id}-shade)" />
  </g>
  <path d={f.legN} fill={fur} />
  <path d={f.legLine} fill="none" stroke={contour} stroke-linecap="round" stroke-width="1.8" opacity={paint.neon ? 0.8 : f.contour} />
  {@render marks('trunk')}
  {#if coat.socks}<path d={f.sockLegN} fill={paint.socks} />{/if}
  {#if !f.armOver}{@render nearArm()}{/if}
  {#if coat.ruff}<path d={RUFF} transform={f.ruffT} fill={coat.ruff} />{/if}
  <g fill="none" stroke={contour} stroke-linecap="round" stroke-width="1.8" opacity={paint.neon ? 0.8 : f.contour}><path d={f.armLine} /><path d={f.toes} /></g>
  {#if wear && wear.neck !== 'none'}<NeckWear kind={wear.neck} {f} {id} glow={paint.neon ? `url(#${id}-neon)` : undefined} />{/if}
  {#if f.tailFront && !f.tailOver}{@render tailAround()}{/if}
  {#if coat.fluff}<g transform={f.headT} fill={paint.head[1]?.[1]}><path d={TUFT} transform={f.tuftLT} /><path d={TUFT} transform={f.tuftRT} /></g>{/if}
  <Face {f} {coat} {build} {paint} {id} {wear} />
  {#if f.tailOver}{@render tailAround()}{/if}
  {#if f.armOver}{@render around(f.armEdge)}{@render nearArm()}{/if}
  {#if f.legOver}
    {@render around(f.legN)}
    <clipPath id="{id}-thigh"><path d={f.thigh} /></clipPath>
    <path d={f.legN} fill={fur} />
    {@render marks('thigh', true)}
    {#if f.legBands}<path d={f.legBands} fill="none" stroke={coat.stripes ?? coat.rosettes?.[0]} stroke-width="3.4" stroke-linecap="round" opacity=".85" />{/if}
    {#if coat.socks}<path d={f.sockLegN} fill={paint.socks} />{/if}
    <path d={f.legToes} fill="none" stroke={paint.neon ? contour : paint.line} stroke-linecap="round" stroke-width="1.8" opacity={paint.neon ? 0.8 : f.contour} />
  {/if}
</g>
