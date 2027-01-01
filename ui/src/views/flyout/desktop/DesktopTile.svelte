<script lang="ts">
  import Trash from '@lucide/svelte/icons/trash-2';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import { fileGlyph } from '../shelf/files';
  import type { Tile } from './tiles';

  interface Props {
    tile: Tile;
    /** Enter in the search field opens this one. */
    next: boolean;
    /** Only one tile is reached with Tab, the arrows lead to the others. */
    tabindex: 0 | -1;
    onopen: () => void;
    onmenu: (event: MouseEvent & { currentTarget: HTMLElement }) => void;
  }
  let { tile, next, tabindex, onopen, onmenu }: Props = $props();
  const Glyph = $derived(tile.kind === 'bin' ? Trash : fileGlyph({ name: tile.path, isDir: tile.kind === 'folder' }));
</script>

{#snippet glyph()}<Glyph />{/snippet}

<button type="button" class={{ next }} role="option" aria-selected={next} {tabindex} title={tile.name} onclick={onopen} oncontextmenu={onmenu}>
  <AppIcon name={tile.name} target={tile.path} size={44} fallback={tile.kind === 'program' ? undefined : glyph} />
  <span>{tile.name}</span>
</button>

<style>
  button { display: grid; justify-items: center; align-content: start; gap: 7px; min-width: 0; min-height: 101px; padding: 10px 2px 8px; border: 0; border-radius: min(var(--radius), 14px); background: transparent; }
  button:hover { background: var(--hover); }
  button:focus-visible { outline-offset: -2px; }
  .next, .next:hover { background: rgb(var(--accent-rgb) / 0.2); }
  button :global(.icon > svg) { width: 100%; height: 100%; padding: 3px; stroke-width: 1.3; color: var(--accent); }
  span { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; max-width: 100%; font-size: 13px; font-weight: 550; line-height: 1.3; overflow-wrap: anywhere; }
</style>
