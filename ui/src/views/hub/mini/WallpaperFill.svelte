<script lang="ts">
  // Wallpaper of any kind as a still, or moving when `live` is set.
  import type { Palette, Wallpaper } from '$lib/types';
  import { visuals } from '../state/visuals.svelte';
  import { fileUrl } from './files';
  import SceneLive from './SceneLive.svelte';
  import SceneStill from './SceneStill.svelte';

  interface Props {
    wallpaper: Wallpaper;
    palette: Palette;
    /** Size in CSS pixels, decides the resolution of the still. */
    width: number;
    height: number;
    live?: boolean;
    fps?: number;
    quality?: number;
    /** Relation between this picture and the real desktop, so the blur looks the same. */
    zoom?: number;
  }
  let { wallpaper: w, palette, width, height, live = false, fps = 20, quality = 0.6, zoom = 1 }: Props = $props();

  let video = $state<HTMLVideoElement>();
  const fit = $derived(w.fit === 'stretch' ? 'fill' : w.fit === 'center' ? 'none' : w.fit);
  const blur = $derived(w.blur * zoom);

  $effect(() => {
    if (!video) return;
    if (live && !visuals.stopped) void video.play().catch(() => undefined);
    else video.pause();
  });
</script>

<div class="fill" style:background="linear-gradient(160deg, {palette.bg}, {palette.surface})">
  <div class="layer" style:inset="{-blur * 2}px" style:filter={blur > 0.2 ? `blur(${blur}px)` : undefined}>
    {#if w.kind === 'scene'}
      <SceneStill scene={w.scene} {palette} seed={w.seed} {width} {height} />
      {#if live}<SceneLive scene={w.scene} {palette} seed={w.seed} speed={w.speed} {fps} {quality} />{/if}
    {:else if w.kind !== 'color' && w.path}
      {#await fileUrl(w.path) then src}
        {#if w.kind === 'image'}
          <img {src} alt="" style:object-fit={fit} />
        {:else}
          <video bind:this={video} {src} muted loop playsinline preload="metadata" style:object-fit={fit}></video>
        {/if}
      {:catch}
        <span></span>
      {/await}
    {/if}
  </div>
  {#if w.kind === 'color'}<div class="layer" style:background={palette.bg}></div>{/if}
  {#if w.dim > 0}<div class="layer" style:background="rgb(0 0 0 / {w.dim})"></div>{/if}
</div>

<style>
  .fill, .layer { position: absolute; inset: 0; }
  .fill { overflow: hidden; }
  img, video { width: 100%; height: 100%; display: block; }
</style>
