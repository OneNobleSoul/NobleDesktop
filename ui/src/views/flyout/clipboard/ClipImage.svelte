<script lang="ts">
  // Loads the picture only when its row becomes visible.
  import ImageOff from '@lucide/svelte/icons/image-off';
  import { call } from '$lib/ipc';

  let { id, alt }: { id: string; alt: string } = $props();
  let box: HTMLElement;
  let url = $state<string>();

  $effect(() => {
    let current = true;
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry?.isIntersecting) return;
      observer.disconnect();
      call('clip_image', { id }).then(
        (data) => current && (url = data),
        () => current && (url = ''),
      );
    });
    observer.observe(box);
    return () => {
      current = false;
      observer.disconnect();
    };
  });
</script>

<span class="image" bind:this={box}>
  {#if url}<img src={url} {alt} draggable="false" />{:else if url === ''}<ImageOff aria-label={alt} />{/if}
</span>

<style>
  .image { display: grid; place-items: center start; height: 84px; }
  img { max-width: 100%; max-height: 84px; border-radius: 6px; object-fit: contain; }
  .image :global(svg) { width: 22px; height: 22px; color: var(--muted); }
</style>
