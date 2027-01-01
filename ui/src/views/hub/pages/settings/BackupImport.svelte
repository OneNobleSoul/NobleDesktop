<script lang="ts">
  // Dialog that takes over a backup: asks for the file, shows what is in it and what is worth knowing before
  // it happens, and restarts the app with the chosen parts. Also opened by the onboarding.
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import type { BackupMode, BackupPart, BackupPreview } from '$lib/types';
  import BackupParts from './BackupParts.svelte';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();

  const t = translator({
    opening: ['Sicherung einspielen', 'Import backup'], title: ['Sicherung vom {when}', 'Backup of {when}'], version: ['Erstellt mit Version {v}', 'Made with version {v}'], checking: ['Datei wird geprüft', 'Checking the file'],
    mode: ['Art', 'Mode'], add: ['Ergänzen', 'Add'], replace: ['Ersetzen', 'Replace'],
    addText: ['Was hier schon da ist, bleibt. Bei Notizen und Pinnwänden gewinnt die neuere Fassung.', 'What is here stays. For notes and boards the newer version wins.'],
    replaceText: ['Die gewählten Bereiche werden ausgetauscht.', 'The chosen parts are exchanged.'],
    run: ['Einspielen und neu starten', 'Import and restart'], cancel: ['Abbrechen', 'Cancel'],
    restart: ['NobleDesktop startet kurz neu. Der jetzige Stand bleibt 30 Tage erhalten.', 'NobleDesktop restarts briefly. The current state is kept for 30 days.'],
  });

  let preview = $state.raw<BackupPreview | null>(null);
  let left = $state.raw<BackupPart[]>([]);
  let mode = $state<BackupMode>('add');
  let busy = $state(false);
  const wanted = $derived(preview?.parts.filter((p) => p.items && !left.includes(p.id)).map((p) => p.id) ?? []);

  $effect(() => {
    void attempt(() => call('backup_open')).then((opened) => (opened ? (preview = opened) : onclose()));
    return () => void call('backup_close').catch(() => {});
  });

  async function run(): Promise<void> {
    busy = true;
    await attempt(() => call('backup_import', { parts: wanted, mode }));
    busy = false;
  }
  function cancel(): void {
    if (busy || !preview) void attempt(() => call('backup_cancel'));
    else onclose();
  }
</script>

<Modal title={preview ? t('title', { when: formatDate(preview.createdAt, { dateStyle: 'long' }) }) : t('opening')} wide onclose={cancel}>
  {#if preview}
    <p>{t('version', { v: preview.version })}</p>
    <div><BackupParts parts={preview.parts} bind:left /></div>
    <Segmented label={t('mode')} value={mode} options={[{ value: 'add', label: t('add') }, { value: 'replace', label: t('replace') }]} onchange={(next) => (mode = next)} />
    <p>{t(`${mode}Text`)} {t('restart')}</p>
  {:else}
    <p role="status">{t('checking')}</p>
  {/if}
  {#snippet actions()}
    <Button variant="ghost" onclick={cancel}>{t('cancel')}</Button>
    <Button variant="primary" disabled={busy || !wanted.length} onclick={() => void run()}>{t('run')}</Button>
  {/snippet}
</Modal>

<style>
  p { color: var(--muted); text-wrap: pretty; }
  div { margin-bottom: 16px; }
  p:last-child { margin-top: 12px; }
</style>
