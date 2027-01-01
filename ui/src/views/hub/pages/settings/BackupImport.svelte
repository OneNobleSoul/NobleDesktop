<script lang="ts">
  // Dialog that takes over a backup: asks for the file, shows what is in it and what is worth knowing before
  // it happens, and restarts the app with the chosen parts. Also opened by the onboarding.
  import FileX from '@lucide/svelte/icons/file-x';
  import { onMount } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import type { BackupMode, BackupPart, BackupPreview } from '$lib/types';
  import Empty from '../../parts/Empty.svelte';
  import { Job } from '../workspaces/job.svelte';
  import { noteText, remarksFor, unlessCancelled } from './backup';
  import BackupParts from './BackupParts.svelte';
  import BackupRunning from './BackupRunning.svelte';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();

  const t = translator({
    opening: ['Sicherung einspielen', 'Import backup'], title: ['Sicherung vom {when}', 'Backup of {when}'], version: ['Erstellt mit Version {v}.', 'Made with version {v}.'],
    pick: ['Wähle die Datei aus.', 'Choose the file.'], other: ['Andere Datei wählen', 'Choose another file'],
    empty: ['In dieser Datei ist nichts, was sich einspielen lässt', 'There is nothing in this file that can be imported'],
    mode: ['Art', 'Mode'], add: ['Ergänzen', 'Add'], replace: ['Ersetzen', 'Replace'],
    addText: ['Was hier schon da ist, bleibt. Bei Notizen und Pinnwänden gewinnt die neuere Fassung.', 'What is here stays. For notes and boards the newer version wins.'],
    replaceText: ['Die gewählten Bereiche werden ausgetauscht. Was nur hier ist, ist danach weg.', 'The chosen parts are exchanged. What is only here is gone afterwards.'],
    whole: ['Einstellungen werden immer ganz übernommen.', 'Settings are always taken over as a whole.'],
    know: ['Gut zu wissen', 'Good to know'],
    unpacking: ['Datei wird entpackt', 'Unpacking the file'],
    run: ['Einspielen und neu starten', 'Import and restart'], cancel: ['Abbrechen', 'Cancel'],
    restart: ['NobleDesktop startet kurz neu. Der jetzige Stand bleibt 30 Tage erhalten.', 'NobleDesktop restarts briefly. The current state is kept for 30 days.'],
  });

  let preview = $state.raw<BackupPreview | null>(null);
  let left = $state.raw<BackupPart[]>([]);
  let mode = $state<BackupMode>('add');
  const opening = new Job();
  const importing = new Job();
  const parts = $derived(preview?.parts.filter((p) => p.items) ?? []);
  const wanted = $derived(parts.filter((p) => !left.includes(p.id)).map((p) => p.id));
  const remarks = $derived(preview ? [...remarksFor(preview.remarks, wanted), ...preview.leftOut] : []);

  const choose = () =>
    opening.run(async () => {
      preview = null;
      preview = await unlessCancelled(call('backup_open'));
      if (!preview) onclose();
    }, () => {});
  onMount(() => {
    void choose();
    return () => void call('backup_close').catch(() => {});
  });

  const run = () =>
    importing.run(async () => {
      // The app ends in here. Only the browser demo goes on and shows the result.
      if (await unlessCancelled(call('backup_import', { parts: wanted, mode }).then(() => true))) onclose();
    }, () => {});
  function cancel(): void {
    if (opening.isBusy || importing.isBusy) void attempt(() => call('backup_cancel'));
    else onclose();
  }
</script>

<Modal title={preview ? t('title', { when: formatDate(preview.createdAt, { dateStyle: 'long' }) }) : t('opening')} wide onclose={cancel}>
  {#if opening.problem}
    <div class="problem" role="alert"><Empty icon={FileX} title={opening.problem} /></div>
  {:else if !preview || importing.isBusy}
    {#key importing.isBusy}<BackupRunning waiting={t(preview ? 'unpacking' : 'pick')} />{/key}
  {:else if !parts.length}
    <Empty icon={FileX} title={t('empty')} text={remarks.map(noteText).join(' ')} />
  {:else}
    <div class="choice">
      <Segmented label={t('mode')} value={mode} options={[{ value: 'add', label: t('add') }, { value: 'replace', label: t('replace') }]} onchange={(next) => (mode = next)} />
      <p>{t(`${mode}Text`)} {mode === 'add' && wanted.includes('settings') ? t('whole') : ''}</p>
      <BackupParts {parts} bind:left />
      <section aria-label={t('know')}>
        <h3>{t('know')}</h3>
        <ul>
          {#each remarks as note (note.id)}<li>{noteText(note)}</li>{/each}
          <li>{t('version', { v: preview.version })}</li>
        </ul>
      </section>
      <i></i>
    </div>
  {/if}
  {#snippet actions()}
    {#if importing.problem}<small role="alert" class="problem">{importing.problem}</small>{:else if parts.length}<small>{t('restart')}</small>{/if}
    <Button variant="ghost" onclick={cancel}>{t('cancel')}</Button>
    {#if opening.problem || (preview && !parts.length)}<Button variant="primary" onclick={() => void choose()}>{t('other')}</Button>
    {:else if parts.length && !importing.isBusy}<Button autofocus={!!importing.problem} variant="primary" disabled={!wanted.length} onclick={() => void run()}>{t('run')}</Button>{/if}
  {/snippet}
</Modal>

<style>
  .choice { display: grid; gap: 12px; justify-items: start; }
  .choice > :global(ul) { width: 100%; }
  p { color: var(--muted); text-wrap: pretty; }
  section { display: grid; gap: 6px; padding-bottom: 12px; }
  h3 { font-size: 14px; font-weight: 650; }
  ul { columns: 2; column-gap: 20px; margin: 0; padding: 0; color: var(--muted); }
  /* Names from the file can be one long word. */
  li { margin: 0 0 4px 18px; break-inside: avoid; text-wrap: pretty; overflow-wrap: anywhere; }
  /* Shows that the list goes on below. */
  i { position: sticky; bottom: -4px; width: 100%; height: 28px; margin-top: -40px; background: linear-gradient(transparent, var(--surface)); pointer-events: none; }
  small { flex: 1; align-self: center; min-width: 0; color: var(--muted); font-size: 13px; text-wrap: pretty; }
  .problem { color: var(--text); }
</style>
