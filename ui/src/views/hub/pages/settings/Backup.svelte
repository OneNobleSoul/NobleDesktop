<script lang="ts">
  // Backup section: the last one, both dialogs, how an import has ended and the way back from it.
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, formatDate, translator } from '$lib/state/i18n.svelte';
  import type { BackupState } from '$lib/types';
  import Section from '../../parts/Section.svelte';
  import BackupCreate from './BackupCreate.svelte';
  import BackupImport from './BackupImport.svelte';

  const t = translator({
    title: ['Sicherung', 'Backup'],
    hint: ['Alles, was du in NobleDesktop angelegt hast, in einer Datei. Zum Aufheben oder für einen neuen PC.', 'Everything you made in NobleDesktop in one file. To keep, or for a new PC.'],
    last: ['Letzte Sicherung: {when}', 'Last backup: {when}'], never: ['Noch keine Sicherung', 'No backup yet'],
    create: ['Sicherung erstellen', 'Create backup'], restore: ['Sicherung einspielen', 'Import backup'],
    imported: ['Sicherung eingespielt', 'Backup imported'], undone: ['Rückgängig gemacht', 'Undone'], failed: ['Nicht eingespielt, es wurde nichts geändert', 'Not imported, nothing was changed'],
    before: ['Stand vor dem Einspielen vom {when}, {size}. Er wird nach 30 Tagen gelöscht.', 'State before the import on {when}, {size}. It is deleted after 30 days.'],
    undo: ['Rückgängig machen', 'Undo'], forget: ['Jetzt löschen', 'Delete now'],
  });
  const day = (at: number) => formatDate(at, { dateStyle: 'long' });

  let info = $state.raw<BackupState | null>(null);
  let dialog = $state<'create' | 'import' | null>(null);

  const load = async () => void (info = (await attempt(() => call('backup_state'))) ?? info);
  $effect(() => void load());

  const result = $derived(info?.result);
  function close(): void {
    dialog = null;
    void load();
  }
  async function forget(): Promise<void> {
    await attempt(() => call('backup_undo_delete'));
    await load();
  }
</script>

<Section title={t('title')} hint={t('hint')} id="backup">
  {#if result}<p role="status">{t(!result.ok ? 'failed' : result.undone ? 'undone' : 'imported')}</p>{/if}
  <div>
    <Field label={info?.lastAt ? t('last', { when: day(info.lastAt) }) : t('never')}>
      <Button variant="primary" onclick={() => (dialog = 'create')}>{t('create')}</Button>
      <Button onclick={() => (dialog = 'import')}>{t('restore')}</Button>
    </Field>
    {#if info?.undo}
      <Field label={t('undo')} hint={t('before', { when: day(info.undo.importedAt), size: formatBytes(info.undo.bytes) })}>
        <Button variant="ghost" onclick={() => void forget()}>{t('forget')}</Button>
        <Button onclick={() => void attempt(() => call('backup_undo'))}>{t('undo')}</Button>
      </Field>
    {/if}
  </div>
</Section>

{#if dialog === 'create'}<BackupCreate onclose={close} />{:else if dialog === 'import'}<BackupImport onclose={close} />{/if}

<style>
  p { font-weight: 600; }
</style>
