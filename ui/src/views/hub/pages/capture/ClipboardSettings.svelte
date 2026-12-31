<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Settings } from '$lib/types';
  import Chips from '../../parts/Chips.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import Keys from '../../parts/Keys.svelte';
  import Section from '../../parts/Section.svelte';
  import Stepper from '../../parts/Stepper.svelte';

  const t = translator({
    history: ['Verlauf', 'History'],
    on: ['Verlauf führen', 'Keep a history'], onHint: ['Alles, was du kopierst, lässt sich später wieder einfügen.', 'Everything you copy can be pasted again later.'],
    show: ['Verlauf öffnen', 'Open history'], open: ['Öffnen', 'Open'],
    max: ['Einträge behalten', 'Entries to keep'],
    days: ['Löschen nach', 'Delete after'], daysHint: ['Bei 0 bleiben sie, bis die Liste voll ist. Angeheftetes bleibt immer.', 'With 0 they stay until the list is full. Pinned entries always stay.'], dayUnit: ['Tagen', 'days'],
    images: ['Bilder merken', 'Remember images'],
    privacy: ['Geschützt', 'Protected'],
    secrets: ['Passwörter überspringen', 'Skip passwords'], secretsHint: ['Überspringt, was Passwortmanager als geheim markieren, und Text, der wie ein Schlüssel aussieht. Kurze Passwörter können trotzdem im Verlauf landen.', 'Skips what password managers mark as secret and text that looks like a key. Short passwords can still end up in the history.'],
    apps: ['Aus diesen Programmen nie etwas merken', 'Never remember anything from these programs'], appPlaceholder: ['Zum Beispiel keepass.exe', 'For example keepass.exe'], appsEmpty: ['Keine Ausnahmen.', 'No exceptions.'],
    clear: ['Verlauf leeren', 'Clear history'], clearHint: ['Angeheftete Einträge bleiben.', 'Pinned entries stay.'], cleared: ['Verlauf geleert', 'History cleared'],
    clearText: ['Alle kopierten Texte, Links und Bilder werden gelöscht. Angeheftete Einträge bleiben.', 'All copied texts, links and images are deleted. Pinned entries stay.'],
  });

  const c = $derived(app.settings.clipboard);
  const set = (clipboard: Partial<Settings['clipboard']>) => patch({ clipboard });
  let asking = $state(false);

  async function clear(): Promise<void> {
    await attempt(() => call('clip_clear', { keepPinned: true }).then(() => toast(t('cleared'))));
  }
</script>

<Section title={t('history')} id="clipboard">
  <div>
    <Field label={t('on')} hint={t('onHint')}><Toggle checked={app.settings.modules.clipboard} label={t('on')} onchange={(clipboard) => patch({ modules: { clipboard } })} /></Field>
    <Field label={t('show')}>
      {#if app.settings.hotkeys.clipboard}<Keys keys={app.settings.hotkeys.clipboard} />{/if}
      <Button size="sm" onclick={() => void attempt(() => call('flyout_toggle', { id: 'clipboard' }))}>{t('open')}</Button>
    </Field>
    <Field label={t('max')}><Stepper label={t('max')} value={c.maxEntries} min={10} max={2000} step={50} onchange={(maxEntries) => set({ maxEntries })} /></Field>
    <Field label={t('days')} hint={t('daysHint')}><Stepper label={t('days')} value={c.retentionDays} min={0} max={365} step={5} unit={t('dayUnit')} onchange={(retentionDays) => set({ retentionDays })} /></Field>
    <Field label={t('images')}><Toggle checked={c.captureImages} label={t('images')} onchange={(captureImages) => set({ captureImages })} /></Field>
    <Field label={t('clear')} hint={t('clearHint')}><Button variant="danger" onclick={() => (asking = true)}>{t('clear')}</Button></Field>
  </div>
</Section>

<Section title={t('privacy')} id="clipboard-privacy">
  <Field label={t('secrets')} hint={t('secretsHint')}><Toggle checked={c.skipSecrets} label={t('secrets')} onchange={(skipSecrets) => set({ skipSecrets })} /></Field>
  <p>{t('apps')}</p>
  <Chips values={c.excludedApps} label={t('apps')} placeholder={t('appPlaceholder')} empty={t('appsEmpty')} parse={(input) => ({ value: input.trim().toLowerCase() })} onchange={(excludedApps) => set({ excludedApps })} />
</Section>

{#if asking}<Confirm title={t('clear')} text={t('clearText')} confirm={t('clear')} danger onconfirm={() => void clear()} onclose={() => (asking = false)} />{/if}
