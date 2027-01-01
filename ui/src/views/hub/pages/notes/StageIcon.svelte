<script lang="ts">
  // A circle that fills up from idea to done.
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import CircleDashed from '@lucide/svelte/icons/circle-dashed';
  import CircleDot from '@lucide/svelte/icons/circle-dot';
  import CircleSlash from '@lucide/svelte/icons/circle-slash-2';
  import Contrast from '@lucide/svelte/icons/contrast';
  import type { NoteStage } from '$lib/types';

  /** Without a label it only decorates the word next to it. */
  interface Props { stage: NoteStage; label?: string }
  let { stage, label }: Props = $props();
  const icons = { none: CircleSlash, idea: CircleDashed, doing: Contrast, ready: CircleDot, done: CircleCheck };
  const Icon = $derived(icons[stage]);
</script>

<span class={stage} role={label ? 'img' : undefined} aria-label={label} title={label}><Icon size={14} /></span>

<style>
  span { display: grid; flex: none; }
  .doing { color: var(--accent2); }
  .ready, .done { color: var(--accent); }
  .doing :global(path) { fill: currentColor; }
  .ready :global(circle:first-of-type) { r: 5px; fill: currentColor; }
</style>
