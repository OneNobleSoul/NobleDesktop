<script lang="ts">
  // Small button that is on or off, for filters and choices next to each other.
  import type { Snippet } from 'svelte';

  interface Props { pressed: boolean; onclick: () => void; children: Snippet }
  let { pressed, onclick, children }: Props = $props();
</script>

<button type="button" aria-pressed={pressed} {onclick}>{@render children()}</button>

<style>
  button { display: inline-flex; align-items: center; gap: 6px; height: 30px; padding: 0 12px; border: 0; border-radius: 15px; background: var(--hover); color: var(--muted); font-size: 13px; font-weight: 600; white-space: nowrap; transition: background 0.15s; }
  button:hover { color: var(--text); background: var(--press); }
  button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.22); color: var(--text); }
  button :global(svg) { width: 14px; height: 14px; }
</style>
