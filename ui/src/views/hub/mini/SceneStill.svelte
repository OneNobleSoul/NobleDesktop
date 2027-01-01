<script lang="ts">
  // One still of a scene. Renders only once it is near the viewport.
  import { renderStill } from '$lib/scenes';
  import type { Palette } from '$lib/types';
  import { stillSize } from './layout';

  interface Props { scene: string; palette: Palette; seed: number; width: number; height: number }
  let { scene, palette, seed, width, height }: Props = $props();

  let canvas: HTMLCanvasElement;
  let near = $state(false);
  let drawn = $state(false);
  const size = $derived(stillSize(width, height, devicePixelRatio));
  const w = $derived(size.width);
  const h = $derived(size.height);
  const colors = $derived(JSON.stringify(palette));

  $effect(() => {
    const seen = new IntersectionObserver(([entry]) => {
      if (!entry?.isIntersecting) return;
      near = true;
      seen.disconnect();
    }, { rootMargin: '200px' });
    seen.observe(canvas);
    return () => seen.disconnect();
  });

  $effect(() => {
    if (!near || !w || !h) return;
    const options = { scene, seed, palette: JSON.parse(colors) as Palette };
    let stale = false;
    // Dragging a colour or a slider asks for many stills, only the last one counts.
    const wait = setTimeout(async () => {
      const still = await renderStill(options, w, h).catch(() => undefined);
      const context = !stale && still ? canvas.getContext('2d') : null;
      if (!still || !context) return;
      canvas.width = w;
      canvas.height = h;
      context.drawImage(still, 0, 0, w, h);
      drawn = true;
    }, drawn ? 60 : 0);
    return () => {
      stale = true;
      clearTimeout(wait);
    };
  });
</script>

<canvas bind:this={canvas} class={{ drawn }} aria-hidden="true"></canvas>

<style>
  canvas { display: block; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 0.3s; }
  .drawn { opacity: 1; }
</style>
