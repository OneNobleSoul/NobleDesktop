<script lang="ts">
  import type { Component, Snippet } from 'svelte';

  interface Props { icon: Component; title: string; text?: string; children?: Snippet }
  let { icon: Icon, title, text = '', children }: Props = $props();
</script>

<div class="empty">
  <Icon />
  <strong>{title}</strong>
  {#if text}<p>{text}</p>{/if}
  {@render children?.()}
</div>

<style>
  .empty { display: grid; justify-items: center; align-content: center; gap: 8px; padding: 48px 24px; text-align: center; }
  .empty > :global(svg) { width: 34px; height: 34px; stroke-width: 1.5; color: var(--accent); margin-bottom: 4px; }
  strong { font: 650 18px/1.3 var(--font-display); }
  p { max-width: 46ch; color: var(--muted); text-wrap: balance; }
  .empty > :global(.btn) { margin-top: 10px; }
</style>
