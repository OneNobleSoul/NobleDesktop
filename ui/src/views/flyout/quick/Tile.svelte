<script lang="ts">
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import type { Component } from 'svelte';

  interface Props {
    icon: Component;
    name: string;
    text: string;
    /** Undefined for a tile that does something once instead of switching. */
    on?: boolean;
    /** It is on, but not the way it should be. */
    warn?: boolean;
    disabled?: boolean;
    title?: string;
    onclick: () => void;
    /** The arrow at the end, also reached with a right click. */
    more?: { label: string; run: () => void };
  }
  let { icon: Icon, name, text, on, warn = false, disabled = false, title, onclick, more }: Props = $props();
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class={['tile', { on, warn }]}
  oncontextmenu={(e) => {
    e.preventDefault();
    more?.run();
  }}
>
  <button type="button" class="main" aria-pressed={on} {disabled} {title} {onclick}>
    <span class="glyph"><Icon /></span>
    <span class="words"><b>{name}</b><small>{text}</small></span>
  </button>
  {#if more}<button type="button" class="more" title={more.label} aria-label={more.label} onclick={more.run}><ChevronRight /></button>{/if}
</div>

<style>
  .tile { display: flex; min-width: 0; height: 58px; border-radius: min(var(--radius), 14px); background: var(--hover); transition: background 0.18s, color 0.18s; }
  /* The last tile of an odd number takes the whole row. */
  .tile:last-child:nth-child(odd) { grid-column: 1 / -1; }
  .tile:hover { background: var(--press); }
  .on, .on:hover { background: var(--accent); color: var(--on-accent); }
  .warn, .warn:hover { background: #e39a1f; color: #1d1405; }
  button { border: 0; background: transparent; color: inherit; border-radius: inherit; }
  .main { flex: 1; display: flex; align-items: center; gap: 10px; min-width: 0; padding: 0 0 0 12px; text-align: left; }
  .main:only-child { padding-right: 12px; }
  .main:disabled { opacity: 0.6; }
  .main:active .glyph { transform: scale(0.9); }
  .glyph { display: grid; flex: none; transition: transform 0.2s var(--ease); }
  .glyph :global(svg) { width: 21px; height: 21px; stroke-width: 1.9; }
  .words { display: grid; gap: 1px; min-width: 0; line-height: 1.25; }
  b, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { font-size: 14px; font-weight: 650; }
  small { font-size: 12.5px; color: var(--muted); }
  .on small { color: inherit; }
  .more { display: grid; place-items: center; flex: none; width: 24px; padding: 0 2px 0 0; opacity: 0.55; transition: opacity 0.15s; }
  .more:hover, .more:focus-visible { opacity: 1; }
  .more :global(svg) { width: 16px; height: 16px; }
  button:focus-visible { outline-offset: -3px; }
  .on button:focus-visible { outline-color: var(--on-accent); }
</style>
