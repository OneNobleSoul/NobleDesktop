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
  import { live } from '$lib/tools/live';
  import type { OcrLanguage } from '$lib/types';
  import Keys from '../../parts/Keys.svelte';
  import Note from '../../parts/Note.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Text vom Bildschirm', 'Text from the screen'],
    hint: ['Rahmen ziehen, Text ist kopiert. Die Erkennung läuft auf diesem PC.', 'Drag a frame and the text is copied. Recognition runs on this PC.'],
    start: ['Jetzt auswählen', 'Select now'], language: ['Sprache', 'Language'], auto: ['Automatisch', 'Automatic'],
    missing: ['{tag} (nicht mehr installiert)', '{tag} (no longer installed)'],
    loading: ['Sprachen werden gesucht', 'Looking for languages'],
    none: ['In Windows ist keine Sprache mit Texterkennung installiert. Füge in den Einstellungen von Windows eine Sprache hinzu und wähle dabei „Optische Zeichenerkennung“.', 'No language with text recognition is installed in Windows. Add a language in the settings of Windows and include “Optical character recognition”.'],
    settings: ['Einstellungen öffnen', 'Open settings'],
    failed: ['Die Sprachen lassen sich gerade nicht lesen.', 'The languages cannot be read right now.'], again: ['Erneut versuchen', 'Try again'],
    discreet: ['Im diskreten Modus lässt sich Text aus Fenstern von NobleDesktop nicht auswählen.', 'In discreet mode, text in NobleDesktop windows cannot be selected.'],
  });

  let languages = $state.raw<OcrLanguage[] | null>(null);
  let failed = $state(false);
  let isDiscreet = $state(false);

  function load(): void {
    failed = false;
    call('screen_text_languages').then((list) => (languages = list), () => (failed = true));
  }
  load();
  $effect(() => live('discreet', () => call('discreet_state'), ({ status }) => (isDiscreet = status === 'on' || status === 'partly')));

  const keys = $derived(app.settings.hotkeys.screenText);
  const chosen = $derived(app.settings.screenText.language);
  const options = $derived([
    { value: '', label: t('auto') },
    ...(languages ?? []).map((l) => ({ value: l.tag, label: l.name })),
    // Otherwise the list would show nothing at all.
    ...(chosen && !languages?.some((l) => l.tag === chosen) ? [{ value: chosen, label: t('missing', { tag: chosen }) }] : []),
  ]);
</script>

<!-- A language is added outside of this window. -->
<svelte:window onfocus={() => languages?.length === 0 && load()} />

<Section title={t('title')} hint={t('hint')} id="screen-text">
  {#if languages?.length === 0}
    <Note tone="warn">{t('none')}{#snippet action()}<Button onclick={() => void attempt(() => call('open_windows_settings', { page: 'language' }))}>{t('settings')}</Button>{/snippet}</Note>
  {:else}
    <div class="start">
      <Button variant="primary" onclick={() => void attempt(() => call('screen_text'))}><ScanText />{t('start')}</Button>
      {#if keys}<Keys {keys} />{/if}
    </div>
  {/if}
  {#if failed}
    <Field label={t('language')} hint={t('failed')}><Button onclick={load}>{t('again')}</Button></Field>
  {:else if !languages}
    <Field label={t('language')} hint={t('loading')}><span></span></Field>
  {:else if languages.length}
    <Field label={t('language')}><Select label={t('language')} value={chosen} {options} onchange={(language) => patch({ screenText: { language } })} /></Field>
  {/if}
  {#if isDiscreet}<p>{t('discreet')}</p>{/if}
</Section>

<style>
  .start { display: flex; align-items: center; gap: 12px; }
  p { max-width: 64ch; color: var(--muted); font-size: 13px; }
</style>
