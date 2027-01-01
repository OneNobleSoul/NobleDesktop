<script lang="ts">
  // One place in the dock. The icon inside grows, the slot itself keeps its size.
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    children: Snippet;
    /** 0 not running, 1 one window, 2 several. */
    windows?: 0 | 1 | 2;
    focused?: boolean;
    badge?: number;
    pressed?: boolean;
    /** Id of a pinned app, which makes the slot sortable. */
    sortable?: string;
    onclick: () => void;
    onmiddle?: () => void;
    onmenu?: (slot: HTMLElement) => void;
    onpress?: (event: PointerEvent, slot: HTMLElement) => void;
  }
  let { label, children, windows = 0, focused = false, badge = 0, pressed, sortable, onclick, onmiddle, onmenu, onpress }: Props = $props();
</script>

<button
  type="button"
  class="slot"
  data-slot
  data-label={label}
  data-sortable={sortable}
  aria-label={badge ? `${label}, ${badge}` : label}
  aria-pressed={pressed}
  aria-haspopup={onmenu ? 'menu' : undefined}
  {onclick}
  onauxclick={(e) => {
    if (e.button !== 1 || !onmiddle) return;
    e.preventDefault();
    onmiddle();
  }}
  onmousedown={(e) => e.button === 1 && e.preventDefault()}
  oncontextmenu={(e) => {
    if (!onmenu) return;
    e.preventDefault();
    e.stopPropagation();
    onmenu(e.currentTarget);
  }}
  onpointerdown={(e) => onpress?.(e, e.currentTarget)}
>
  <span class="art" data-art>
    {@render children()}
    {#if badge}<span class="badge">{badge > 99 ? '99+' : badge}</span>{/if}
  </span>
  {#if windows}<span class={['dots', { focused, several: windows === 2 }]}></span>{/if}
</button>

<style>
  .slot {
    position: relative; display: grid; place-items: center; flex: none; width: var(--along); height: var(--across); padding: 0;
    border: 0; background: transparent; color: inherit; touch-action: none;
  }
  /* The gap to the screen edge belongs to the slot, so it is hit without aiming. */
  .slot::after { content: ''; position: absolute; inset: 0; margin: var(--reach-out); }
  .slot:focus-visible { outline: none; }
  .slot:focus-visible .art { outline: 2px solid var(--accent); outline-offset: 3px; border-radius: calc(var(--icon) * 0.26); }
  .art { position: relative; display: grid; place-items: center; width: var(--icon); height: var(--icon); transform-origin: var(--origin); transition: filter 0.15s; }
  .slot:active .art { filter: brightness(0.82); }
  .slot:global([data-dragging]) { z-index: 3; }
  .slot:global([data-dragging]) .art { scale: 1.12; filter: drop-shadow(0 6px 10px rgb(0 0 0 / 0.4)); }
  .dots { position: absolute; inset: var(--dots); margin: auto; width: 4px; height: 4px; border-radius: 2px; background: currentColor; opacity: 0.6; transition: width 0.2s var(--ease), height 0.2s var(--ease), opacity 0.2s; }
  .several { width: var(--dots-w); height: var(--dots-h); background: linear-gradient(currentColor, currentColor) 0 0 / 4px 4px no-repeat, linear-gradient(currentColor, currentColor) 100% 100% / 4px 4px no-repeat; border-radius: 1.5px; }
  .focused { width: var(--pill-w); height: var(--pill-h); background: var(--accent); opacity: 1; }
  .badge {
    position: absolute; top: -4px; right: -5px; min-width: 18px; padding: 0 5px; border-radius: 9px; background: var(--accent); color: var(--on-accent);
    font-size: 11px; font-weight: 750; line-height: 18px; text-align: center; font-variant-numeric: tabular-nums;
  }
</style>
