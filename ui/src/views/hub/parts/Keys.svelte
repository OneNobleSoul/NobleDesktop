<script lang="ts">
  import { hotkeyParts } from '../pages/settings/hotkeys';
  import { locale } from '$lib/state/i18n.svelte';

  interface Props { keys: string }
  let { keys }: Props = $props();
</script>

<span>{#each hotkeyParts(keys, locale.current) as part, i (i)}<kbd>{part}</kbd>{/each}</span>

<style>
  span { display: inline-flex; gap: 4px; vertical-align: baseline; }
  kbd { padding: 1px 7px; border-radius: 6px; background: var(--press); font: 600 13px/1.5 var(--font); white-space: nowrap; }
</style>
