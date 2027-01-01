<script lang="ts">
  // Background of one monitor. Lies behind the desktop icons and never takes the focus.
  import { untrack } from 'svelte';
  import { on } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { type Layer, markReady, pointerIn, settle, stack } from './layers';
  import MediaLayer from './MediaLayer.svelte';
  import SceneLayer from './SceneLayer.svelte';

  const FADE_MS = 700;

  const wallpaper = $derived(app.settings.appearance.wallpaper);
  const shown = $derived(enabled('wallpaper'));

  let layers = $state.raw<Layer[]>([]);
  let nextId = 1;
  let paused = $state(false);
  let pointer = $state.raw({ x: 0.5, y: 0.5 });

  $effect(() => {
    const next = shown ? $state.snapshot(wallpaper) : null;
    layers = next ? stack(untrack(() => layers), next, nextId++) : [];
  });

  $effect(() => on('visuals:paused', (value) => { paused = value; }));

  $effect(() => {
    if (!shown || !wallpaper.parallax) return;
    return on('pointer', ({ x, y }) => {
      pointer = pointerIn(x, y, innerWidth, innerHeight) ?? pointer;
    });
  });

  // The layers below are gone as soon as the new one covers them.
  const timers = new Set<ReturnType<typeof setTimeout>>();
  $effect(() => () => timers.forEach(clearTimeout));

  /** Layers may call this from inside their own effects, so it must not make them depend on the stack. */
  const appear = (id: number) => untrack(() => {
    if (layers.some((l) => l.id === id && l.ready)) return;
    layers = markReady(layers, id);
    const timer = setTimeout(() => {
      timers.delete(timer);
      layers = settle(layers, id);
    }, FADE_MS + 50);
    timers.add(timer);
  });
</script>

{#if shown}
  <main style:--fade="{FADE_MS}ms">
    {#each layers as layer (layer.id)}
      <div class={['layer', { ready: layer.ready }]}>
        {#if layer.key === 'scene'}
          <SceneLayer wallpaper={layer.wallpaper} {paused} {pointer} onready={() => appear(layer.id)} />
        {:else if layer.key === 'color'}
          <div class="color" {@attach () => appear(layer.id)}></div>
        {:else}
          <MediaLayer wallpaper={layer.wallpaper} {paused} {pointer} onready={() => appear(layer.id)} />
        {/if}
      </div>
    {/each}
    <div class="veil" style:--dim={wallpaper.dim} style:backdrop-filter={wallpaper.blur > 0 ? `blur(${wallpaper.blur}px)` : 'none'}></div>
  </main>
{/if}

<style>
  main {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: var(--bg);
  }
  .layer {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: var(--bg);
    opacity: 0;
    transition: opacity var(--fade) ease-in-out;
  }
  .layer.ready { opacity: 1; }
  .color { height: 100%; }
  .veil {
    position: absolute;
    inset: 0;
    background: rgb(0 0 0 / var(--dim));
    transition: background var(--fade) ease-in-out;
  }
</style>
