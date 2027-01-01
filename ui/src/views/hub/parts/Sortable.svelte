<script lang="ts" generics="T extends { id: string }">
  // List whose rows can be moved with the mouse or, on the handle, with the arrow keys.
  import GripVertical from '@lucide/svelte/icons/grip-vertical';
  import type { Snippet } from 'svelte';
  import { flip } from 'svelte/animate';
  import { translator } from '$lib/state/i18n.svelte';
  import { reducedMotion } from '../state/visuals.svelte';
  import { moveItem } from '../util/list';

  interface Props { items: T[]; label: string; name: (item: T) => string; onmove: (items: T[]) => void; row: Snippet<[T]> }
  let { items, label, name, onmove, row }: Props = $props();
  const t = translator({ move: ['{name} verschieben, Pfeiltasten hoch und runter', 'Move {name}, arrow keys up and down'] });

  let list = $state<HTMLElement>();
  let order = $state.raw<T[] | null>(null);
  let dragged = $state<string | null>(null);
  const shown = $derived(order ?? items);

  function start(e: PointerEvent, id: string): void {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    dragged = id;
    order = [...items];
  }
  function drag(e: PointerEvent): void {
    if (!dragged || !order || !list) return;
    const from = order.findIndex((x) => x.id === dragged);
    const rows = [...list.children] as HTMLElement[];
    const box = list.getBoundingClientRect();
    const to = rows.findIndex((r) => e.clientY - box.top < r.offsetTop - list!.offsetTop + r.offsetHeight);
    if (to >= 0 && to !== from) order = moveItem(order, from, to);
  }
  function end(): void {
    if (order && order.some((x, i) => x.id !== items[i]?.id)) onmove(order);
    dragged = order = null;
  }
  function key(e: KeyboardEvent, id: string): void {
    const step = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const from = items.findIndex((x) => x.id === id);
    if (from + step >= 0 && from + step < items.length) onmove(moveItem(items, from, from + step));
  }
</script>

<ul bind:this={list} aria-label={label}>
  {#each shown as item (item.id)}
    <li class={{ dragged: item.id === dragged }} animate:flip={{ duration: reducedMotion() ? 0 : 160 }}>
      <button type="button" class="grip" aria-label={t('move', { name: name(item) })} onpointerdown={(e) => start(e, item.id)} onpointermove={drag} onpointerup={end} onpointercancel={end} onkeydown={(e) => key(e, item.id)}>
        <GripVertical />
      </button>
      {@render row(item)}
    </li>
  {/each}
</ul>

<style>
  ul { position: relative; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 12px; min-height: 48px; border-radius: 10px; }
  li + li { box-shadow: 0 -1px var(--line); }
  .dragged { background: var(--hover); }
  .grip { display: grid; place-items: center; width: 26px; height: 36px; margin-left: -6px; padding: 0; border: 0; border-radius: 8px; background: transparent; color: var(--muted); touch-action: none; }
  .grip:hover { color: var(--text); background: var(--hover); }
  .grip :global(svg) { width: 16px; height: 16px; pointer-events: none; }
</style>
