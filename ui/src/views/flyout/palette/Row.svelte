<script lang="ts">
  // One line of the results. The search field keeps the focus and handles the keys, see PalettePanel.
  import type { Snippet } from 'svelte';

  interface Props {
    id: string;
    selected: boolean;
    title?: string;
    onselect: () => void;
    onrun: () => void;
    /** The pointer moved with the button down. */
    ondrag?: () => void;
    children: Snippet;
  }
  let { id, selected, title, onselect, onrun, ondrag, children }: Props = $props();

  let start: { x: number; y: number } | null = null;
  let dragged = false;

  function down(e: PointerEvent): void {
    start = e.button === 0 ? { x: e.clientX, y: e.clientY } : null;
    dragged = false;
  }
  function move(e: PointerEvent): void {
    if (!e.buttons && !selected && (e.movementX || e.movementY)) onselect();
    if (!ondrag || !start || e.buttons !== 1 || Math.hypot(e.clientX - start.x, e.clientY - start.y) < 6) return;
    start = null;
    dragged = true;
    ondrag();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class={['row', { selected }]}
  {id}
  {title}
  role="option"
  aria-selected={selected}
  tabindex="-1"
  onmousedown={(e) => e.preventDefault()}
  onpointerdown={down}
  onpointermove={move}
  onclick={() => !dragged && onrun()}
>
  {@render children()}
</div>

<style>
  .row { display: grid; grid-template-columns: 28px minmax(0, 1fr) auto; align-items: center; gap: 14px; height: 44px; padding: 0 14px 0 10px; border-radius: min(var(--radius), 12px); }
  .selected { background: rgb(var(--accent-rgb) / 0.18); }
</style>
