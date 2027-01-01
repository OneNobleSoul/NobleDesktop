<script lang="ts">
  // Copying text from the screen: start it, its hotkey and the language. Without a language Windows can read
  // it has to say how to add one.
  import ScanText from '@lucide/svelte/icons/scan-text';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { OcrLanguage } from '$lib/types';
  import Keys from '../../parts/Keys.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Text vom Bildschirm', 'Text from the screen'],
    hint: ['Rahmen ziehen, Text ist kopiert. Die Erkennung läuft auf diesem PC.', 'Drag a frame and the text is copied. Recognition runs on this PC.'],
    start: ['Jetzt auswählen', 'Select now'], language: ['Sprache', 'Language'], auto: ['Automatisch', 'Automatic'],
    none: ['In Windows ist keine Sprache mit Texterkennung installiert.', 'No language with text recognition is installed in Windows.'], settings: ['Einstellungen öffnen', 'Open settings'],
  });

  let languages = $state.raw<OcrLanguage[] | null>(null);
  $effect(() => void attempt(() => call('screen_text_languages')).then((list) => (languages = list ?? null)));
  const keys = $derived(app.settings.hotkeys.screenText);
</script>

<Section title={t('title')} hint={t('hint')} id="screen-text">
  <div class="start">
    <Button variant="primary" onclick={() => void attempt(() => call('screen_text'))}><ScanText />{t('start')}</Button>
    {#if keys}<Keys {keys} />{/if}
  </div>
  <div>
    {#if languages?.length}
      <Field label={t('language')}>
        <Select label={t('language')} value={app.settings.screenText.language} options={[{ value: '', label: t('auto') }, ...languages.map((l) => ({ value: l.tag, label: l.name }))]} onchange={(language) => patch({ screenText: { language } })} />
      </Field>
    {:else if languages}
      <Field label={t('language')} hint={t('none')}><Button onclick={() => void attempt(() => call('open_windows_settings', { page: 'language' }))}>{t('settings')}</Button></Field>
    {/if}
  </div>
</Section>

<style>
  .start { display: flex; align-items: center; gap: 12px; }
</style>
