<script lang="ts">
  import { untrack } from 'svelte';
  import { EffectRenderer } from '$lib/effects';
  import type { Effects } from '$lib/types';
  import { visuals } from '../state/visuals.svelte';

  interface Props { effects: Effects; color: string }
  let { effects, color }: Props = $props();

  let canvas: HTMLCanvasElement;
  let renderer = $state.raw<EffectRenderer>();
  const options = $derived({ kind: effects.kind, intensity: effects.intensity, wind: effects.wind, color });

  $effect(() => {
    const created = new EffectRenderer(canvas, untrack(() => options));
    renderer = created;
    return () => created.destroy();
  });
  $effect(() => renderer?.update(options));
  $effect(() => renderer?.setPaused(visuals.stopped));
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
</style>
