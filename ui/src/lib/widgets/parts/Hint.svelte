<script lang="ts">
  // Empty state, missing setup or error: one sentence and at most one way forward.
  import type { Component, Snippet } from 'svelte';

  interface Props { icon?: Component; text: string; action?: { label: string; run: () => void }; children?: Snippet }
  let { icon: Icon, text, action, children }: Props = $props();
</script>

<div class="hint">
  {#if Icon}<span class="icon"><Icon /></span>{/if}
  <p>{text}</p>
  {#if action}<button type="button" onclick={action.run}>{action.label}</button>{/if}
  {@render children?.()}
</div>

<style>
  .hint { flex: 1; min-height: 0; display: grid; place-content: center; justify-items: center; gap: 8px; padding: 4px 8px; text-align: center; color: var(--muted); }
  .icon :global(svg) { display: block; width: 26px; height: 26px; stroke-width: 1.6; opacity: 0.8; }
  p { max-width: 26ch; line-height: 1.35; text-wrap: balance; }
  button { margin-top: 2px; border: 0; border-radius: 9px; padding: 6px 14px; background: var(--accent); color: var(--on-accent); font-weight: 650; font-size: 13px; }
  button:hover { filter: brightness(1.08); }
  button:active { transform: scale(0.97); }
  @container (max-height: 130px) {
    .icon { display: none; }
    p { font-size: 13px; }
  }
</style>
