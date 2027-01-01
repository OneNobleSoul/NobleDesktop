<script lang="ts">
  // Picture of a note: a scene in the colours of the look, or a file.
  import ImageOff from '@lucide/svelte/icons/image-off';
  import { app } from '$lib/state/app.svelte';
  import { fileUrl } from '../../mini/files';
  import SceneStill from '../../mini/SceneStill.svelte';
  import { parseCover } from './cover';
  import { thumb, THUMB_WIDTH } from './thumbs';

  interface Props {
    cover: string;
    /** Size in CSS pixels, decides the resolution. */
    width: number;
    height: number;
    /** Shown instead of a file that is gone. */
    gone?: string;
  }
  let { cover, width, height, gone = '' }: Props = $props();

  let near = $state(false);
  let broken = $state('');
  const parsed = $derived(parseCover(cover));
  const path = $derived(parsed?.kind === 'file' ? parsed.path : '');
  const file = $derived(near && path ? (width > THUMB_WIDTH ? fileUrl(path) : thumb(path)) : null);

  function watch(element: HTMLElement): () => void {
    const seen = new IntersectionObserver(([entry]) => {
      if (!entry?.isIntersecting) return;
      near = true;
      seen.disconnect();
    }, { rootMargin: '200px' });
    seen.observe(element);
    return () => seen.disconnect();
  }
</script>

{#snippet missing()}<p><ImageOff />{gone}</p>{/snippet}

<div class="cover">
  {#if parsed?.kind === 'scene'}
    <SceneStill scene={parsed.scene} palette={app.settings.appearance.palette} seed={parsed.seed} {width} {height} />
  {:else if path}
    <div {@attach watch}>
      {#await file then src}
        {#if src && src === broken}{@render missing()}{:else if src}<img {src} alt="" draggable="false" decoding="async" onerror={() => (broken = src)} />{/if}
      {:catch}
        {@render missing()}
      {/await}
    </div>
  {/if}
</div>

<style>
  .cover { position: absolute; inset: 0; background: linear-gradient(135deg, rgb(var(--accent-rgb) / 0.28), rgb(var(--accent2-rgb) / 0.2)); overflow: hidden; }
  div div { height: 100%; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; }
  p { display: flex; align-items: center; justify-content: center; gap: 10px; height: 100%; padding: 8px 20px; color: var(--muted); }
  p :global(svg) { flex: none; width: 20px; height: 20px; }
</style>
