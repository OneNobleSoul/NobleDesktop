<script lang="ts">
  import Unlink from '@lucide/svelte/icons/unlink';
  import { translator } from '$lib/state/i18n.svelte';
  import { appIcon } from '$lib/tools/appIcons';
  import type { ShelfItem } from '$lib/types';
  import { fileGlyph } from './files';

  interface Props {
    item: ShelfItem;
    selected: boolean;
    onpick: (event: MouseEvent) => void;
    onopen: () => void;
    /** The pointer left the tile with the button down. */
    ondrag: () => void;
  }
  let { item, selected, onpick, onopen, ondrag }: Props = $props();
  const t = translator({ missing: ['{name}, nicht mehr da', '{name}, no longer there'] });

  let icon = $state('');
  $effect(() => {
    let current = true;
    if (item.exists) void appIcon(item.path).then((url) => current && (icon = url));
    return () => (current = false);
  });
  const Glyph = $derived(item.exists ? fileGlyph(item) : Unlink);

  let start: { x: number; y: number } | null = null;
  function move(e: PointerEvent): void {
    if (!start || e.buttons !== 1 || Math.hypot(e.clientX - start.x, e.clientY - start.y) < 6) return;
    start = null;
    ondrag();
  }
</script>

<button
  type="button"
  class={['tile', { selected, missing: !item.exists }]}
  role="option"
  aria-selected={selected}
  aria-label={item.exists ? item.name : t('missing', { name: item.name })}
  title={item.path}
  onclick={onpick}
  ondblclick={onopen}
  onpointerdown={(e) => (start = e.button === 0 ? { x: e.clientX, y: e.clientY } : null)}
  onpointermove={move}
  onpointerup={() => (start = null)}
>
  <span class="art">{#if icon}<img src={icon} alt="" draggable="false" onerror={() => (icon = '')} />{:else}<Glyph />{/if}</span>
  <span class="name">{item.name}</span>
</button>

<style>
  .tile { display: grid; justify-items: center; align-content: start; gap: 8px; min-width: 0; padding: 14px 6px 10px; border: 0; border-radius: min(var(--radius), 14px); background: transparent; touch-action: none; }
  .tile:hover { background: var(--hover); }
  .selected, .selected:hover { background: rgb(var(--accent-rgb) / 0.2); }
  .art { display: grid; place-items: center; width: 52px; height: 52px; }
  .art :global(svg) { width: 42px; height: 42px; stroke-width: 1.3; color: var(--accent); }
  img { max-width: 100%; max-height: 100%; object-fit: contain; }
  .name { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; max-width: 100%; font-size: 13px; font-weight: 550; line-height: 1.3; overflow-wrap: anywhere; }
  .missing .name { color: var(--muted); text-decoration: line-through; }
  .missing .art :global(svg) { width: 32px; height: 32px; color: var(--muted); }
</style>
