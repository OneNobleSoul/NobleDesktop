<script lang="ts">
  // Remark that needs to be read. Not a decoration, so use it rarely.
  import Info from '@lucide/svelte/icons/info';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import type { Snippet } from 'svelte';

  interface Props { tone?: 'info' | 'warn'; children: Snippet; action?: Snippet }
  let { tone = 'info', children, action }: Props = $props();
</script>

<div class={['note', tone]} role="note">
  {#if tone === 'warn'}<TriangleAlert />{:else}<Info />{/if}
  <p>{@render children()}</p>
  {@render action?.()}
</div>

<style>
  .note { display: flex; align-items: flex-start; gap: 12px; padding: 12px 14px; border-radius: var(--r-tile); background: rgb(var(--accent-rgb) / 0.1); }
  .note > :global(svg) { flex: none; width: 18px; height: 18px; margin-top: 1px; color: var(--accent); }
  .warn { background: rgb(227 154 31 / 0.14); }
  .warn > :global(svg) { color: var(--warn); }
  p { flex: 1; text-wrap: pretty; }
  .note > :global(.btn) { flex: none; align-self: center; }
</style>
