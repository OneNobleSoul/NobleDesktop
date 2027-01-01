<script lang="ts">
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { locale, translator } from '$lib/state/i18n.svelte';
  import type { ScreenTextResult } from '$lib/types';
  import { keyNames, type PanelProps } from '../panel';

  let {}: PanelProps = $props();

  const t = translator({
    empty: ['Noch kein Text.', 'No text yet.'],
    press: ['Drücke {keys}.', 'Press {keys}.'],
  });

  let last = $state.raw<ScreenTextResult | null>(null);
  void attempt(() => call('screen_text_last')).then((result) => (last = result ?? null));
  const hotkey = $derived(app.settings.hotkeys.screenText);
</script>

{#if last}
  <pre>{last[last.form]}</pre>
{:else}
  <p>{t('empty')} {hotkey && t('press', { keys: keyNames(hotkey, locale.current) })}</p>
{/if}

<style>
  pre { margin: 0; padding: 18px; overflow: auto; white-space: pre-wrap; font: inherit; }
  p { margin: 0; padding: 18px; color: var(--muted); }
</style>
