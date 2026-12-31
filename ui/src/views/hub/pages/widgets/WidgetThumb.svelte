<script lang="ts">
  // One widget with sample content, scaled into a tile. Mounted only when it comes near the viewport.
  import type { WidgetDef } from '$lib/widgets/registry';
  import WidgetFrame from '$lib/widgets/WidgetFrame.svelte';

  interface Props { def: WidgetDef; width: number; height: number }
  let { def, width, height }: Props = $props();
  const scale = $derived(Math.min(1, width / def.size.w, height / def.size.h));

  let box: HTMLElement;
  let near = $state(false);
  $effect(() => {
    const seen = new IntersectionObserver(([entry]) => {
      if (!entry?.isIntersecting) return;
      near = true;
      seen.disconnect();
    }, { rootMargin: '300px' });
    seen.observe(box);
    return () => seen.disconnect();
  });
</script>

<div bind:this={box} style:width="{def.size.w * scale}px" style:height="{def.size.h * scale}px" aria-hidden="true">
  {#if near}
    <div class="real" style:transform="scale({scale})"><WidgetFrame material="flat" widget={{ id: `sample-${def.kind}`, kind: def.kind, monitor: 0, x: 0, y: 0, ...def.size, config: {} }} /></div>
  {/if}
</div>

<style>
  .real { transform-origin: 0 0; width: max-content; }
</style>
