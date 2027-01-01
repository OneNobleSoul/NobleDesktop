<script lang="ts">
  import type { Snippet } from 'svelte';
  interface Props { title: string; note?: string; children?: Snippet }
  let { title, note = '', children }: Props = $props();
</script>

<header>
  <h3>{title}</h3>
  {#if note}<span>{note}</span>{/if}
  {#if children}<div>{@render children()}</div>{/if}
</header>

<style>
  header { flex: none; display: flex; align-items: baseline; gap: 8px; min-width: 0; }
  h3 { flex: none; max-width: 100%; font: 650 17px/1.2 var(--font-display); letter-spacing: -0.01em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  span { min-width: 0; overflow: hidden; text-overflow: ellipsis; color: var(--muted); font-size: 13px; white-space: nowrap; font-variant-numeric: tabular-nums; }
  div { flex: none; margin-left: auto; align-self: center; display: flex; gap: 2px; margin-block: -6px; margin-right: -6px; }
</style>
