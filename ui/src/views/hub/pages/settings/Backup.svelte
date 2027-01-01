<script lang="ts">
  // Backup section: the last one, both dialogs, how an import has ended and the way back from it.
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, formatDate, translator } from '$lib/state/i18n.svelte';
  import type { BackupState } from '$lib/types';
  import Confirm from '../../parts/Confirm.svelte';
  import Note from '../../parts/Note.svelte';
  import Section from '../../parts/Section.svelte';
  import { counted, noteText } from './backup';
  import BackupCreate from './BackupCreate.svelte';
  import BackupImport from './BackupImport.svelte';

  const t = translator({
    title: ['Sicherung', 'Backup'],
    hint: ['Alles, was du in NobleDesktop angelegt hast, in einer Datei. Zum Aufheben oder für einen neuen PC.', 'Everything you made in NobleDesktop in one file. To keep, or for a new PC.'],
    last: ['Letzte Sicherung: {when}', 'Last backup: {when}'], never: ['Noch keine Sicherung', 'No backup yet'],
    unknown: ['Der Stand der Sicherungen lässt sich nicht laden', 'The state of the backups cannot be loaded'], again: ['Nochmal versuchen', 'Try again'],
    create: ['Sicherung erstellen', 'Create backup'], restore: ['Sicherung einspielen', 'Import backup'],
    imported: ['Sicherung eingespielt: {numbers}.', 'Backup imported: {numbers}.'], nothing: ['Sicherung eingespielt. Es war schon alles da.', 'Backup imported. Everything was here already.'],
    undone: ['Rückgängig gemacht. Der Stand von vor dem Einspielen ist wieder da.', 'Undone. The state from before the import is back.'],
    failed: ['Nicht eingespielt, es wurde nichts geändert.', 'Not imported, nothing was changed.'],
    pending: ['Noch nicht eingespielt. Windows hat eine Datei nicht freigegeben, deshalb ist alles wie vorher. NobleDesktop versucht es beim nächsten Start noch einmal.', 'Not imported yet. Windows did not release a file, so everything is as before. NobleDesktop tries again at the next start.'],
    pendingUndo: ['Noch nicht rückgängig gemacht. Windows hat eine Datei nicht freigegeben, deshalb ist alles wie vorher. NobleDesktop versucht es beim nächsten Start noch einmal.', 'Not undone yet. Windows did not release a file, so everything is as before. NobleDesktop tries again at the next start.'],
    stop: ['Nicht mehr versuchen', 'Stop trying'],
    undo: ['Rückgängig machen', 'Undo'], before: ['Stand vor dem Einspielen vom {when}, {size}. Er wird nach 30 Tagen gelöscht.', 'State before the import on {when}, {size}. It is deleted after 30 days.'],
    redo: ['Doch wieder einspielen', 'Import again after all'], redoBefore: ['Stand vor dem Rückgängigmachen vom {when}, {size}. Er wird nach 30 Tagen gelöscht.', 'State before undoing on {when}, {size}. It is deleted after 30 days.'],
    undoText: ['NobleDesktop startet kurz neu und ist wieder auf dem Stand vom {when}. Was du seitdem in den eingespielten Bereichen geändert hast, kommt auf die Seite und bleibt 30 Tage erhalten.', 'NobleDesktop restarts briefly and goes back to the state of {when}. What you have changed since then in the imported parts is put aside and kept for 30 days.'],
    run: ['Rückgängig machen und neu starten', 'Undo and restart'], runRedo: ['Einspielen und neu starten', 'Import and restart'],
    forget: ['Jetzt löschen', 'Delete now'], forgetTitle: ['Alten Stand löschen?', 'Delete the old state?'], forgetText: ['Danach gibt es kein Zurück mehr.', 'There is no way back after that.'],
  });
  const day = (at: number) => formatDate(at, { dateStyle: 'long' });

  let info = $state.raw<BackupState | null>(null);
  let failed = $state(false);
  let busy = $state(false);
  let dialog = $state<'create' | 'import' | 'undo' | 'forget' | null>(null);

  async function load(): Promise<void> {
    const state = await attempt(() => call('backup_state'));
    failed = !state;
    if (state) info = state;
  }
  $effect(() => void load());

  const result = $derived(info?.result);
  const undo = $derived(info?.undo);
  const outcome = $derived.by(() => {
    if (!result) return '';
    if (result.pending) return t(result.undone ? 'pendingUndo' : 'pending');
    if (!result.ok) return t('failed');
    if (result.undone) return t('undone');
    return result.parts.length ? t('imported', { numbers: result.parts.map(counted).join(', ') }) : t('nothing');
  });

  function close(): void {
    dialog = null;
    void load();
  }
  async function change(command: 'backup_undo' | 'backup_undo_delete' | 'backup_close'): Promise<void> {
    if (busy) return;
    busy = true;
    await attempt(() => call(command));
    busy = false;
    await load();
  }
</script>

<Section title={t('title')} hint={t('hint')} id="backup">
  {#if result}
    <div role="status">
      <Note tone={result.ok ? 'info' : 'warn'}>
        {outcome}
        {#each result.notes as note (note.id)}<br />{noteText(note)}{/each}
        {#snippet action()}{#if result.pending}<Button size="sm" disabled={busy} onclick={() => void change('backup_close')}>{t('stop')}</Button>{/if}{/snippet}
      </Note>
    </div>
  {/if}
  <div>
    <Field label={info ? (info.lastAt ? t('last', { when: day(info.lastAt) }) : t('never')) : failed ? t('unknown') : ''}>
      {#if failed && !info}
        <Button onclick={() => void load()}>{t('again')}</Button>
      {:else}
        <Button variant="primary" onclick={() => (dialog = 'create')}>{t('create')}</Button>
        <Button disabled={!info || result?.pending} onclick={() => (dialog = 'import')}>{t('restore')}</Button>
      {/if}
    </Field>
    {#if undo && !result?.pending}
      <Field label={t(undo.undone ? 'redo' : 'undo')} hint={t(undo.undone ? 'redoBefore' : 'before', { when: day(undo.importedAt), size: formatBytes(undo.bytes) })}>
        <Button variant="ghost" disabled={busy} onclick={() => (dialog = 'forget')}>{t('forget')}</Button>
        <Button disabled={busy} onclick={() => (dialog = 'undo')}>{t(undo.undone ? 'redo' : 'undo')}</Button>
      </Field>
    {/if}
  </div>
</Section>

{#if dialog === 'create'}<BackupCreate onclose={close} />
{:else if dialog === 'import'}<BackupImport onclose={close} />
{:else if dialog === 'undo' && undo}
  <Confirm title={t(undo.undone ? 'redo' : 'undo')} text={t('undoText', { when: formatDate(undo.importedAt, { dateStyle: 'long', timeStyle: 'short' }) })} confirm={t(undo.undone ? 'runRedo' : 'run')} onconfirm={() => void change('backup_undo')} onclose={() => (dialog = null)} />
{:else if dialog === 'forget'}
  <Confirm title={t('forgetTitle')} text={t('forgetText')} confirm={t('forget')} danger onconfirm={() => void change('backup_undo_delete')} onclose={() => (dialog = null)} />
{/if}
