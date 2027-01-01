<script lang="ts">
  // The problem report. Nothing is sent: the user reads it, changes it and decides where it goes.
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { REPO } from '$lib/repo';
  import { translator } from '$lib/state/i18n.svelte';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();

  const t = translator({
    title: ['Problem melden', 'Report a problem'],
    text: [
      'Das hilft beim Suchen des Fehlers. NobleDesktop schickt nichts ab. Namen, Pfade und Adressen sind entfernt, lies den Text trotzdem kurz durch und lösche, was niemand sehen soll.',
      'This helps to find the fault. NobleDesktop sends nothing. Names, paths and addresses are removed, but please read the text and delete what nobody should see.',
    ],
    building: ['Bericht wird erstellt', 'Creating the report'], field: ['Bericht', 'Report'],
    copy: ['Kopieren', 'Copy'], copied: ['Bericht kopiert', 'Report copied'], save: ['Speichern', 'Save'], saved: ['Bericht gespeichert', 'Report saved'],
    github: ['Auf GitHub melden', 'Report on GitHub'],
    paste: ['Bericht kopiert. Füge ihn auf der Seite ein. Dort kann ihn jeder lesen.', 'Report copied. Paste it on the page. Everyone can read it there.'],
  });

  let report = $state('');
  let isReady = $state(false);

  $effect(() => {
    void attempt(() => call('report_build', { renderer: '' })).then((text) => {
      report = text ?? '';
      isReady = true;
    });
  });

  async function copy(message: string): Promise<void> {
    await navigator.clipboard.writeText(report);
    toast(message);
  }
  async function publish(): Promise<void> {
    await copy(t('paste'));
    await call('open_url', { url: `${REPO}/issues/new` });
  }
  async function save(): Promise<void> {
    if (await call('report_save', { text: report })) toast(t('saved'));
  }
</script>

<Modal title={t('title')} wide {onclose}>
  <p>{t('text')}</p>
  <textarea bind:value={report} aria-label={t('field')} placeholder={isReady ? '' : t('building')} readonly={!isReady} spellcheck="false"></textarea>
  {#snippet actions()}
    <Button disabled={!report} onclick={() => void attempt(() => copy(t('copied')))}>{t('copy')}</Button>
    <Button disabled={!report} onclick={() => void attempt(save)}>{t('save')}</Button>
    <Button variant="primary" disabled={!report} onclick={() => void attempt(publish)}>{t('github')}</Button>
  {/snippet}
</Modal>

<style>
  p { margin-bottom: 14px; color: var(--muted); text-wrap: pretty; }
  textarea { display: block; width: 100%; height: 360px; padding: 12px 14px; border: 1px solid var(--line); border-radius: 10px; background: rgb(var(--bg-rgb) / 0.35); font: 13px/1.55 'JetBrains Mono Variable', monospace; resize: vertical; }
  textarea:focus { outline: none; border-color: var(--accent); }
</style>
