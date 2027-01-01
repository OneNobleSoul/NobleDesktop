<script lang="ts">
  import { untrack } from 'svelte';
  import { SceneRenderer, type SceneOptions } from '$lib/scenes';
  import { app } from '$lib/state/app.svelte';
  import type { Wallpaper } from '$lib/types';
  import { blurScale, type Point } from './layers';

  interface Props { wallpaper: Wallpaper; paused: boolean; pointer: Point; onready: () => void }
  let { wallpaper, paused, pointer, onready }: Props = $props();

  let canvas: HTMLCanvasElement;
  let renderer: SceneRenderer | undefined;

  const palette = $derived($state.snapshot(app.settings.appearance.palette));
  const options = $derived<SceneOptions>({
    scene: wallpaper.scene,
    palette,
    speed: wallpaper.speed,
    seed: wallpaper.seed,
    fps: app.settings.performance.wallpaperFps,
    scale: app.settings.performance.renderScale * blurScale(wallpaper.blur),
  });

  $effect(() => {
    // Without WebGL2 the first frame is reported right here, inside this effect.
    renderer = untrack(() => new SceneRenderer(canvas, { ...options, onFirstFrame: onready }));
    return () => renderer?.destroy();
  });
  $effect(() => renderer?.update(options));
  $effect(() => renderer?.update({ pointer: wallpaper.parallax ? pointer : undefined }));
  $effect(() => renderer?.setPaused(paused));
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { display: block; width: 100%; height: 100%; }
</style>
