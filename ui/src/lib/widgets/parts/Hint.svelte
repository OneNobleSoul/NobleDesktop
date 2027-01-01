<script lang="ts">
  // Empty state, missing setup or error: one sentence and at most one way forward.
  import type { Component, Snippet } from 'svelte';

  interface Props { icon?: Component; text: string; action?: { label: string; run: () => void }; children?: Snippet }
  let { icon: Icon, text, action, children }: Props = $props();
</script>

<div class="hint">
  {#if Icon}<span class="icon"><Icon /></span>{/if}
  <p>{text}</p>
  {#if action}<button type="button" title={action.label} onclick={action.run}>{#if Icon}<Icon aria-hidden="true" />{/if}<span>{action.label}</span></button>{/if}
  {@render children?.()}
</div>

<style>
  .hint { flex: 1; min-width: 0; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr); align-content: center; justify-items: center; gap: 8px; padding: 4px 8px; text-align: center; color: var(--muted); }
  .icon :global(svg) { display: block; width: 26px; height: 26px; stroke-width: 1.6; opacity: 0.8; }
  p { max-width: 26ch; line-height: 1.35; text-wrap: balance; }
  button { margin-top: 2px; border: 0; border-radius: 9px; padding: 6px 14px; background: var(--accent); color: var(--on-accent); font-weight: 650; font-size: 13px; }
  button:hover { filter: brightness(1.08); }
  button:active { transform: scale(0.97); }
  button :global(svg) { display: none; width: 18px; height: 18px; }
  @container (max-height: 130px) {
    .icon { display: none; }
    p { font-size: 13px; }
  }
  /* No room for both: the button says enough. */
  @container (max-height: 119px) and (max-width: 139px) {
    .hint { padding: 0; }
    p:has(+ button) { display: none; }
    button { max-width: 100%; padding-inline: 10px; }
  }
  /* Too narrow for words: the icon becomes the button. */
  @container (max-width: 115px) {
    .hint { padding-inline: 0; }
    button { max-width: none; padding-inline: 10px; }
    .icon:has(~ button), p:has(+ button), button:has(> :global(svg)) span { display: none; }
    button :global(svg) { display: block; }
  }
  /* Between a title and an input line there is less room. */
  @container (max-height: 215px) {
    .hint:not(:first-child, :last-child) { padding-block: 0; }
    .hint:not(:first-child, :last-child) .icon { display: none; }
  }
  @container (max-height: 170px) {
    .hint:not(:only-child) .icon { display: none; }
  }
  @container (max-height: 180px) {
    .hint:not(:first-child, :last-child) p { display: -webkit-box; font-size: 13px; line-clamp: 2; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  }
  @container (max-height: 150px) {
    .hint:not(:first-child, :last-child) p { display: none; }
  }
</style>
