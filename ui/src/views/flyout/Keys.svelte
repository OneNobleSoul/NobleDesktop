<script lang="ts">
  // Row of keyboard hints at the bottom of a panel.
  let { hints }: { hints: { keys: string; text: string }[] } = $props();
</script>

<span class="keys">
  {#each hints as h (h.keys)}<span><kbd>{h.keys}</kbd>{h.text}</span>{/each}
</span>

<style>
  .keys { display: flex; gap: 14px; min-width: 0; overflow: hidden; color: var(--muted); font-size: 12.5px; white-space: nowrap; }
  kbd { margin-right: 6px; font: inherit; font-weight: 700; color: var(--text); }
</style>
