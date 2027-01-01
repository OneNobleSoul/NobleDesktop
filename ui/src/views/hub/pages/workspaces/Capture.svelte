<script lang="ts">
  // Makes a workspace from the windows that are open now, or renews the places of one.
  import { untrack } from 'svelte';
  import AppWindow from '@lucide/svelte/icons/app-window';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Workspace } from '$lib/types';
  import Check from '../../parts/Check.svelte';
  import Empty from '../../parts/Empty.svelte';
  import EntryIcon from './EntryIcon.svelte';
  import { Job, reason } from './job.svelte';
  import { choices, MAX_ENTRIES, type Choice } from './layout';
  import Picture from './Picture.svelte';

  interface Props { workspace: Workspace | null; onclose: () => void }
  let { workspace, onclose }: Props = $props();

  const t = translator({
    fresh: ['Jetzige Anordnung merken', 'Remember this layout'], again: ['{name}: Anordnung neu merken', '{name}: remember the layout again'],
    name: ['Name', 'Name'], example: ['Zum Beispiel Coden oder Schreiben', 'For example Coding or Writing'],
    windows: ['Was soll dazugehören?', 'What should be part of it?'], take: ['{name} übernehmen', 'Include {name}'],
    loading: ['Offene Fenster werden gelesen.', 'Reading the open windows.'], failed: ['Die offenen Fenster lassen sich nicht lesen', 'The open windows cannot be read'],
    none: ['Gerade ist kein Fenster offen', 'No window is open right now'], noneText: ['Öffne deine Programme, ordne sie an und lies die Fenster noch einmal.', 'Open your programs, arrange them and read the windows again.'],
    reload: ['Noch einmal lesen', 'Read again'],
    minimized: ['Minimiert', 'Minimised'], closed: ['Gerade nicht offen, der Platz bleibt', 'Not open right now, the place stays'], opens: ['Wird nur geöffnet', 'Is only opened'],
    limit: ['Höchstens {max} Einträge. Nimm {n} heraus.', 'At most {max} entries. Take out {n}.'],
    titles: ['Die Titel der Fenster werden nicht gespeichert.', 'The titles of the windows are not stored.'],
    cancel: ['Abbrechen', 'Cancel'], save: ['Speichern', 'Save'],
  });

  let name = $state(untrack(() => workspace?.name ?? ''));
  let list = $state.raw<Choice[] | null>(null);
  let unread = $state('');
  const job = new Job();
  const chosen = $derived(list?.filter((choice) => choice.chosen).map((choice) => choice.entry) ?? []);

  async function read(): Promise<void> {
    unread = '';
    list = null;
    try {
      list = choices(await call('workspace_capture'), workspace?.entries ?? []);
    } catch (e) {
      unread = reason(e);
    }
  }
  $effect(() => void read());

  const choose = (id: string, on: boolean) => (list = list?.map((choice) => (choice.entry.id === id ? { ...choice, chosen: on } : choice)) ?? null);

  const base = $derived(workspace ?? { id: '', look: '', hotkey: '', confirmed: false });
  const save = () => job.run(() => call('workspace_save', { workspace: { ...base, name: name.trim(), entries: chosen } }), onclose);
</script>

<Modal title={workspace ? t('again', { name: workspace.name }) : t('fresh')} wide {onclose}>
  <form id="capture" onsubmit={(e) => { e.preventDefault(); void save(); }}>
    <!-- svelte-ignore a11y_autofocus -->
    <TextField bind:value={name} label={t('name')} placeholder={t('example')} maxlength={60} autofocus={!workspace} />
    {#if list?.length}
      <div class="columns">
        <div class="entries">
          <h3>{t('windows')}</h3>
          <ul>
            {#each list as { entry, title, chosen, note } (entry.id)}
              <li class={{ off: !chosen }}>
                <Check checked={chosen} label={t('take', { name: entry.name })} onchange={(on) => choose(entry.id, on)} />
                <EntryIcon {...entry} />
                <span><strong>{entry.name}</strong><small>{[note && t(note), title !== entry.name && title].filter(Boolean).join(', ')}</small></span>
              </li>
            {/each}
          </ul>
        </div>
        <Picture entries={chosen} width={250} height={170} />
      </div>
      <p>{chosen.length > MAX_ENTRIES ? t('limit', { max: MAX_ENTRIES, n: chosen.length - MAX_ENTRIES }) : t('titles')}</p>
    {:else if list || unread}
      <Empty icon={AppWindow} title={t(unread ? 'failed' : 'none')} text={unread || t('noneText')}><Button onclick={() => void read()}><RefreshCw />{t('reload')}</Button></Empty>
    {:else}
      <p class="loading" role="status">{t('loading')}</p>
    {/if}
  </form>
  {#snippet actions()}
    {#if job.problem}<p class="problem" role="alert">{job.problem}</p>{/if}
    <Button variant="ghost" onclick={onclose}>{t('cancel')}</Button>
    <Button type="submit" form="capture" variant="primary" disabled={job.isBusy || !name.trim() || !chosen.length || chosen.length > MAX_ENTRIES}>{t('save')}</Button>
  {/snippet}
</Modal>

<style>
  form { display: grid; grid-template-columns: minmax(0, 1fr); gap: 16px; }
  .columns { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: start; gap: 24px; }
  .columns > :global(.picture) { position: sticky; top: 4px; }
  h3 { margin: 0 0 4px; font: 650 15px/1.3 var(--font); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 12px; min-height: 52px; }
  li + li { border-top: 1px solid var(--line); }
  li > span:last-child { display: grid; min-width: 0; }
  .off > :global(:not(button)) { opacity: 0.55; }
  strong, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-weight: 600; }
  small, p { color: var(--muted); font-size: 13px; }
  .loading { padding: 60px 0; text-align: center; }
  .problem { flex: 1; align-self: center; margin: 0; color: color-mix(in srgb, #e2485c 70%, var(--text)); font-size: 13px; overflow-wrap: anywhere; }
</style>
