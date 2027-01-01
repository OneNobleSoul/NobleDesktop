<script lang="ts">
  // Dialog that writes a backup: choose parts, see what stays out, progress that can be cancelled, and what
  // was missing at the end.
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, translator } from '$lib/state/i18n.svelte';
  import type { BackupPart, BackupPartInfo } from '$lib/types';
  import BackupParts from './BackupParts.svelte';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();

  const t = translator({
    title: ['Sicherung erstellen', 'Create backup'],
    open: ['Die Datei ist nicht verschlüsselt. Wer sie hat, kann deine Notizen lesen.', 'The file is not encrypted. Anyone who has it can read your notes.'],
    without: ['Nicht dabei: Kalenderlinks, Zwischenablage, Ablage, Anmeldungen bei Nachrichtendiensten und Downloads.', 'Not included: calendar links, clipboard, shelf, sign-ins of message services and downloads.'],
    save: ['Speichern unter', 'Save as'], cancel: ['Abbrechen', 'Cancel'], done: ['Sicherung gespeichert, {size}', 'Backup saved, {size}'],
  });

  let parts = $state.raw<BackupPartInfo[]>([]);
  let left = $state.raw<BackupPart[]>([]);
  let busy = $state(false);
  const wanted = $derived(parts.filter((p) => p.items && !left.includes(p.id)).map((p) => p.id));
  $effect(() => void attempt(() => call('backup_state')).then((state) => (parts = state?.parts ?? [])));

  async function save(): Promise<void> {
    busy = true;
    const created = await attempt(() => call('backup_create', { parts: wanted }));
    busy = false;
    if (!created) return;
    toast(t('done', { size: formatBytes(created.bytes) }));
    onclose();
  }
  function cancel(): void {
    if (busy) void attempt(() => call('backup_cancel'));
    else onclose();
  }
</script>

<Modal title={t('title')} wide onclose={cancel}>
  <div><BackupParts {parts} bind:left /></div>
  <p>{t('without')}</p>
  <p><strong>{t('open')}</strong></p>
  {#snippet actions()}
    <Button variant="ghost" onclick={cancel}>{t('cancel')}</Button>
    <Button variant="primary" disabled={busy || !wanted.length} onclick={() => void save()}>{t('save')}</Button>
  {/snippet}
</Modal>

<style>
  p { margin-top: 12px; color: var(--muted); text-wrap: pretty; }
  strong { color: var(--text); font-weight: 600; }
</style>
