<script lang="ts">
  // One settings row: label and hint on the left, control on the right.
  import type { Snippet } from 'svelte';

  interface Props { label: string; hint?: string; stacked?: boolean; children: Snippet }
  let { label, hint = '', stacked = false, children }: Props = $props();
</script>

<div class={["row", { stacked }]}>
  <div class="text">
    <span>{label}</span>
    {#if hint}<small>{hint}</small>{/if}
  </div>
  <div class="control">{@render children()}</div>
</div>

<style>
  .row { display: flex; align-items: center; justify-content: space-between; gap: 24px; min-height: 52px; padding: 8px 0; }
  .row + :global(.row) { border-top: 1px solid var(--line); }
  .stacked { display: grid; gap: 10px; justify-content: stretch; }
  /* A screen that is not connected has a long name. */
  .stacked .control :global(select) { max-width: 100%; }
  .text { display: grid; gap: 2px; min-width: 0; }
  small { color: var(--muted); font-size: 13px; max-width: 60ch; }
  .control { display: flex; align-items: center; gap: 10px; flex: 0 1 auto; min-width: 0; }
  /* None of them can become narrower than it is. */
  .control:has(> :global(:is([role='switch'], [role='radiogroup'], select, button + button))) { flex: none; }
  /* Beside a select a hint can get too narrow to be read. Then the select goes below it. */
  .row:has(> .control > :global(select)):has(small) { flex-wrap: wrap; row-gap: 10px; }
  .row:has(> .control > :global(select)) > .text:has(small) { flex: 1 1 180px; }
  .row:not(.stacked) .control :global(input[type='range']) { width: 200px; }
</style>
