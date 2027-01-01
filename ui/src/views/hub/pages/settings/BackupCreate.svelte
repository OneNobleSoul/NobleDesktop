<script lang="ts">
  // Dialog that writes a backup: choose parts, see what stays out, progress that can be cancelled, and what
  // was missing at the end.
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import { onMount } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, translator } from '$lib/state/i18n.svelte';
  import type { BackupCreated, BackupPart, BackupPartInfo } from '$lib/types';
  import Note from '../../parts/Note.svelte';
  import { Job } from '../workspaces/job.svelte';
  import { LARGE, noteText, unlessCancelled } from './backup';
  import BackupParts from './BackupParts.svelte';
  import BackupRunning from './BackupRunning.svelte';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();

  const t = translator({
    title: ['Sicherung erstellen', 'Create backup'],
    open: ['Die Datei ist nicht verschlüsselt. Wer sie hat, kann deine Notizen lesen.', 'The file is not encrypted. Anyone who has it can read your notes.'],
    without: ['Nicht dabei: Kalenderlinks, Zwischenablage, Ablage, Anmeldungen bei Nachrichtendiensten und Downloads.', 'Not included: calendar links, clipboard, shelf, sign-ins of message services and downloads.'],
    loading: ['Inhalte werden gezählt', 'Counting the contents'], again: ['Noch einmal', 'Try again'],
    sum: ['Zusammen {size}', '{size} in total'], where: ['Wähle einen Ort für die Datei.', 'Choose a place for the file.'],
    save: ['Speichern unter', 'Save as'], cancel: ['Abbrechen', 'Cancel'],
    done: ['Sicherung gespeichert, {size}', 'Backup saved, {size}'], show: ['Im Ordner zeigen', 'Show in folder'], close: ['Fertig', 'Done'],
  });

  let parts = $state.raw<BackupPartInfo[]>([]);
  let left = $state.raw<BackupPart[]>([]);
  let created = $state.raw<BackupCreated | null>(null);
  const loading = new Job();
  const saving = new Job();
  const chosen = $derived(parts.filter((p) => !left.includes(p.id)));
  const size = $derived(chosen.reduce((bytes, p) => bytes + p.bytes, 0));

  const load = () =>
    loading.run(async () => {
      parts = (await call('backup_state')).parts.filter((p) => p.items);
      left = parts.filter((p) => p.id === 'media' && p.bytes > LARGE).map((p) => p.id);
    }, () => {});
  onMount(() => void load());

  const save = () => saving.run(async () => (created = await unlessCancelled(call('backup_create', { parts: chosen.map((p) => p.id) }))), () => {});
  function cancel(): void {
    if (saving.isBusy) void attempt(() => call('backup_cancel'));
    else onclose();
  }
</script>

<Modal title={t('title')} wide onclose={cancel}>
  {#if created}
    <div class="done">
      <CircleCheck />
      <div>
        <strong role="status">{t('done', { size: formatBytes(created.bytes) })}</strong>
        <p class="path">{created.path}</p>
        {#each created.leftOut as note (note.id)}<p>{noteText(note)}</p>{/each}
      </div>
    </div>
  {:else if saving.isBusy}
    <BackupRunning waiting={t('where')} />
  {:else if parts.length}
    <div class="choice">
      <Note tone="warn">{t('open')}</Note>
      <BackupParts {parts} bind:left />
      <p>{t('without')}</p>
    </div>
  {:else if loading.problem}
    <p role="alert">{loading.problem}</p>
  {:else}
    <p role="status">{t('loading')}</p>
  {/if}
  {#snippet actions()}
    {#if created}
      <Button onclick={() => void attempt(() => call('reveal_path', { path: created!.path }))}>{t('show')}</Button>
      <Button autofocus variant="primary" onclick={onclose}>{t('close')}</Button>
    {:else}
      {#if saving.problem}<small role="alert" class="problem">{saving.problem}</small>
      {:else if parts.length && !saving.isBusy}<small>{t('sum', { size: formatBytes(size) })}</small>{/if}
      <Button variant="ghost" onclick={cancel}>{t('cancel')}</Button>
      {#if loading.problem}<Button variant="primary" onclick={() => void load()}>{t('again')}</Button>
      {:else if !saving.isBusy}<Button autofocus variant="primary" disabled={!chosen.length} onclick={() => void save()}>{t('save')}</Button>{/if}
    {/if}
  {/snippet}
</Modal>

<style>
  p { color: var(--muted); text-wrap: pretty; }
  .choice { display: grid; gap: 14px; }
  .done { display: flex; gap: 14px; }
  .done > :global(svg) { flex: none; width: 26px; height: 26px; color: var(--accent); }
  .done > div { display: grid; gap: 6px; min-width: 0; }
  strong { font: 650 17px/1.5 var(--font-display); }
  .path { overflow-wrap: anywhere; user-select: text; }
  small { flex: 1; align-self: center; min-width: 0; color: var(--muted); font-size: 13px; text-wrap: pretty; }
  .problem { color: var(--text); }
</style>
