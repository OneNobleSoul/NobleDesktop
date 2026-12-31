<script lang="ts">
  // Text with the matching parts in the colour of the look.
  import { highlight } from '$lib/tools/fuzzy';

  let { text, ranges }: { text: string; ranges: [number, number][] } = $props();
</script>

{#each highlight(text, ranges) as part, i (i)}{#if part.hit}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}

<style>
  mark { background: none; color: var(--accent); }
</style>
