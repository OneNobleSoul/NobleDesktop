<script lang="ts">
  import { untrack } from 'svelte';
  import { SceneRenderer } from '$lib/scenes';
  import type { Palette } from '$lib/types';
  import { visuals } from '../state/visuals.svelte';

  interface Props { scene: string; palette: Palette; seed: number; speed: number; fps: number; quality: number }
  let { scene, palette, seed, speed, fps, quality }: Props = $props();

  let canvas: HTMLCanvasElement;
  let renderer = $state.raw<SceneRenderer>();
  const options = $derived({ scene, palette: $state.snapshot(palette), seed, speed, fps, scale: quality });

  $effect(() => {
    const created = new SceneRenderer(canvas, untrack(() => options));
    renderer = created;
    return () => created.destroy();
  });
  $effect(() => renderer?.update(options));
  $effect(() => renderer?.setPaused(visuals.stopped));
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
</style>
