<script lang="ts">
  import TextQuote from '@lucide/svelte/icons/text-quote';
  import { oneLine, type TextSnippet } from '$lib/snippets/store';

  interface Props { snippet: TextSnippet; index: number; selected: boolean; onselect: () => void; oninsert: () => void }
  let { snippet, index, selected, onselect, oninsert }: Props = $props();
</script>

<!-- The search field keeps the focus and handles the keys, see ClipboardPanel. Scrolling below a resting pointer selects nothing. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class={['row', { selected }]} id="clip-{index}" role="option" aria-selected={selected} tabindex="-1" onpointermove={(e) => !selected && (e.movementX || e.movementY) && onselect()} onclick={oninsert}>
  <TextQuote aria-hidden="true" />
  <span><strong>{snippet.title}</strong><small>{oneLine(snippet.text)}</small></span>
  {#if index < 9}<kbd>{index + 1}</kbd>{/if}
</div>

<style>
  .row { display: grid; grid-template-columns: 22px minmax(0, 1fr) auto; gap: 12px; padding: 9px 12px; border-radius: min(var(--radius), 12px); content-visibility: auto; contain-intrinsic-size: auto 56px; }
  .row > :global(svg) { justify-self: center; width: 17px; height: 21px; color: var(--muted); }
  .selected { background: rgb(var(--accent-rgb) / 0.18); }
  .selected > :global(svg) { color: var(--accent); }
  span { display: grid; gap: 2px; min-width: 0; }
  strong, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-size: 14.5px; font-weight: 600; }
  small { color: var(--muted); font: 500 12.5px/1.5 'JetBrains Mono Variable', 'Cascadia Code', monospace; font-variant-ligatures: none; }
  kbd { min-width: 12px; color: var(--muted); font: 600 12.5px/21px var(--font); text-align: center; font-variant-numeric: tabular-nums; }
</style>
