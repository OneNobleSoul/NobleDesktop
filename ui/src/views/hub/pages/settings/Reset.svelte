<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Einstellungen', 'Settings'],
    reset: ['Einstellungen zurücksetzen', 'Reset settings'], hint: ['Alles auf Anfang. Eigene Looks, Notizen und Aufgaben bleiben.', 'Back to the start. Own looks, notes and tasks stay.'],
    text: ['Aussehen, Tastenkürzel, Dock und alle Schalter bekommen ihre Startwerte.', 'Appearance, hotkeys, dock and all switches get their initial values.'],
    run: ['Zurücksetzen', 'Reset'], done: ['Einstellungen zurückgesetzt', 'Settings reset'],
  });
  let asking = $state(false);

  async function reset(): Promise<void> {
    if (await attempt(() => call('reset_settings'))) toast(t('done'));
  }
</script>

<Section title={t('title')} id="reset">
  <Field label={t('reset')} hint={t('hint')}><Button variant="danger" onclick={() => (asking = true)}>{t('run')}</Button></Field>
</Section>

{#if asking}<Confirm title={t('reset')} text={t('text')} confirm={t('run')} danger onconfirm={() => void reset()} onclose={() => (asking = false)} />{/if}
