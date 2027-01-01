<script lang="ts">
  // The problem report. Nothing is sent: the user reads it, changes it and decides where it goes.
  import { onMount } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { translated } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { REPO } from '$lib/repo';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Confirm from './Confirm.svelte';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();

  const t = translator({
    title: ['Problem melden', 'Report a problem'],
    text: [
      'Das hilft beim Suchen des Fehlers. NobleDesktop schickt nichts ab. Namen, Pfade und Adressen sind entfernt, lies den Text trotzdem kurz durch und lösche, was niemand sehen soll.',
      'This helps to find the fault. NobleDesktop sends nothing. Names, paths and addresses are removed, but please read the text and delete what nobody should see.',
    ],
    building: ['Bericht wird erstellt', 'Creating the report'], field: ['Bericht', 'Report'],
    failed: ['Der Bericht ließ sich nicht erstellen.', 'The report could not be created.'], again: ['Noch einmal', 'Try again'],
    problem: ['Das hat nicht geklappt: {error}', 'That did not work: {error}'],
    copy: ['Kopieren', 'Copy'], copied: ['Bericht kopiert', 'Report copied'], save: ['Speichern', 'Save'], saved: ['Bericht gespeichert', 'Report saved'],
    github: ['Auf GitHub melden', 'Report on GitHub'], close: ['Schließen', 'Close'],
    discard: ['Bericht verwerfen?', 'Discard the report?'], discardText: ['Was du daran geändert hast, ist danach weg.', 'What you have changed in it is gone afterwards.'], discardDo: ['Verwerfen', 'Discard'],
    paste: ['Bericht kopiert. Füge ihn auf der Seite ein. Dort kann ihn jeder lesen.', 'Report copied. Paste it on the page. Everyone can read it there.'],
  });

  let report = $state('');
  /** The report as it was made, copied or saved last. */
  let kept = '';
  let leaving = $state(false);
  let step = $state<'building' | 'ready' | 'failed'>('building');
  let isSaving = $state(false);
  /** Next to the buttons, because it stays there while the user goes on. */
  let note = $state('');

  let isBusy = false;

  /** One thing at a time, a double click would open the page on GitHub twice. */
  async function run(work: () => Promise<string>): Promise<void> {
    if (isBusy) return;
    isBusy = true;
    note = '';
    try {
      note = await work();
    } catch (e) {
      const error = e instanceof Error ? e.message : String(e);
      note = translated(error) ?? t('problem', { error });
    } finally {
      isBusy = false;
    }
  }

  /** What WebGL draws with. A page that fell back to the processor explains a slow wallpaper. */
  function renderer(): string {
    const gl = document.createElement('canvas').getContext('webgl2');
    const info = gl?.getExtension('WEBGL_debug_renderer_info');
    const name: unknown = info && gl?.getParameter(info.UNMASKED_RENDERER_WEBGL);
    gl?.getExtension('WEBGL_lose_context')?.loseContext();
    return typeof name === 'string' ? name : '';
  }

  async function build(): Promise<string> {
    step = 'building';
    try {
      kept = report = await call('report_build', { renderer: renderer() });
      step = 'ready';
    } catch (e) {
      step = 'failed';
      throw e;
    }
    return '';
  }
  onMount(() => void run(build));

  async function copy(): Promise<string> {
    await navigator.clipboard.writeText(report);
    kept = report;
    return t('copied');
  }
  async function save(): Promise<string> {
    isSaving = true;
    try {
      const text = report;
      if (!(await call('report_save', { text }))) return '';
      kept = text;
      return t('saved');
    } finally {
      isSaving = false;
    }
  }
  async function publish(): Promise<string> {
    await copy();
    const { version, osBuild } = app.env;
    const where = new URLSearchParams({ template: 'fehler.yml', version: osBuild ? `${version}, Windows 10.0.${osBuild}` : version });
    await call('open_url', { url: `${REPO}/issues/new?${where}` });
    return t('paste');
  }
  const close = () => (report === kept ? onclose() : (leaving = true));
</script>

<Modal title={t('title')} wide onclose={close}>
  <p>{t('text')}</p>
  {#if step === 'failed'}
    <div>{t('failed')}<Button size="sm" onclick={() => void run(build)}>{t('again')}</Button></div>
  {:else}
    <textarea bind:value={report} aria-label={t('field')} aria-busy={step === 'building'} placeholder={step === 'building' ? t('building') : ''} readonly={step === 'building'} spellcheck="false"></textarea>
  {/if}
  {#snippet actions()}
    <small role="status">{note}</small>
    <Button variant="ghost" onclick={close}>{t('close')}</Button>
    <Button disabled={!report} onclick={() => void run(copy)}>{t('copy')}</Button>
    <Button disabled={!report || isSaving} onclick={() => void run(save)}>{t('save')}</Button>
    <Button variant="primary" disabled={!report} onclick={() => void run(publish)}>{t('github')}</Button>
  {/snippet}
</Modal>
{#if leaving}<Confirm title={t('discard')} text={t('discardText')} confirm={t('discardDo')} danger onconfirm={onclose} onclose={() => (leaving = false)} />{/if}

<style>
  p { margin-bottom: 14px; color: var(--muted); text-wrap: pretty; }
  div { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 12px 14px; border: 1px solid var(--line); border-radius: 10px; }
  small { flex: 1; text-wrap: balance; min-width: 0; align-self: center; color: var(--muted); font-size: 13px; overflow-wrap: anywhere; }
  textarea { display: block; width: 100%; height: 360px; padding: 12px 14px; border: 1px solid var(--line); border-radius: 10px; background: rgb(var(--bg-rgb) / 0.35); font: 13px/1.55 'JetBrains Mono Variable', monospace; resize: vertical; }
  textarea:focus { outline: none; border-color: var(--accent); }
</style>
