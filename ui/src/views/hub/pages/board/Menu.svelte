<script lang="ts">
  // Button that opens a small panel below it. Closes on Escape and on a click elsewhere.
  import type { Component, Snippet } from 'svelte';
  import IconButton from '$lib/components/IconButton.svelte';

  interface Props { label: string; icon: Component; children: Snippet<[close: () => void]> }
  let { label, icon: Icon, children }: Props = $props();
  let open = $state(false);
  let root: HTMLDivElement;

  function close(): void {
    open = false;
    if (root.contains(document.activeElement)) root.querySelector('button')?.focus();
  }
</script>

<!-- The keyboard may still belong to the board while the panel is open, so Escape is caught here. -->
<svelte:window
  onpointerdowncapture={(e) => { if (open && !root.contains(e.target as Node)) open = false; }}
  onkeydowncapture={(e) => { if (open && e.key === 'Escape') { e.stopPropagation(); close(); } }}
/>

<div class="menu" bind:this={root}>
  <IconButton {label} active={open} aria-expanded={open} onclick={() => (open = !open)}><Icon /></IconButton>
  {#if open}<div class="panel">{@render children(close)}</div>{/if}
</div>

<style>
  .menu { position: relative; }
  .panel { position: absolute; top: calc(100% + 10px); right: 0; z-index: 3; padding: 8px; border-radius: var(--r-tile); background: var(--surface); box-shadow: 0 0 0 1px var(--line), 0 14px 34px rgb(0 0 0 / 0.3); }
</style>
