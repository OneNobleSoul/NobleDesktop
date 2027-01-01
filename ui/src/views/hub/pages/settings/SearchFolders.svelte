<script lang="ts">
  // Folders of the file search.
  import Folder from '@lucide/svelte/icons/folder';
  import FolderPlus from '@lucide/svelte/icons/folder-plus';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled, flushSettings, patch } from '$lib/state/app.svelte';
  import { formatDate, formatNumber, local, locale, translator } from '$lib/state/i18n.svelte';
  import { folderName } from '$lib/tools/folders';
  import { live } from '$lib/tools/live';
  import type { FileIndexState } from '$lib/types';
  import Note from '../../parts/Note.svelte';
  import Section from '../../parts/Section.svelte';
  import { hotkeyParts } from './hotkeys';

  const t = translator({
    title: ['Dateisuche', 'File search'],
    hint: ['Drück {keys} und tippe einen Teil des Namens. Ein Wort aus dem Namen des Ordners grenzt die Suche ein.', 'Press {keys} and type part of the name. A word from the name of the folder narrows it down.'],
    hintUnset: ['Tippe in der Schnellsuche einen Teil des Namens. Ein Kürzel für sie legst du unter Tastenkürzel fest.', 'Type part of the name in the quick search. Its hotkey can be set under Hotkeys.'],
    find: ['Dateien finden', 'Find files'],
    findHint: ['Gelesen werden nur Name, Größe und Datum. Keine Datei wird geöffnet, und nichts davon verlässt diesen PC.', 'Only name, size and date are read. No file is opened, and none of it leaves this PC.'],
    folders: ['Hier wird gesucht', 'Where to search'],
    foldersHint: ['Unterordner gehören dazu. Versteckte Ordner und Programmdaten bleiben außen vor.', 'Subfolders are included. Hidden folders and program data are left out.'],
    add: ['Ordner hinzufügen', 'Add a folder'], remove: ['{name} nicht mehr durchsuchen', 'Stop searching {name}'],
    known: ['Dieser Ordner steht schon in der Liste.', 'This folder is already in the list.'],
    reset: ['Zurück zu den Standardordnern', 'Back to the default folders'],
    missing: ['Gerade nicht erreichbar', 'Cannot be reached right now'],
    count: ['{n} Dateien und Ordner', '{n} files and folders'], one: ['1 Eintrag', '1 entry'],
    at: ['Zuletzt eingelesen um {when}', 'Last read at {when}'], atDay: ['Zuletzt eingelesen am {when}', 'Last read on {when}'],
    soon: ['Noch nicht eingelesen', 'Not read yet'], reading: ['Die Ordner werden gerade eingelesen', 'The folders are being read right now'],
    again: ['Neu einlesen', 'Read again'], busy: ['Liest ein', 'Reading'],
    full: ['Mehr als eine halbe Million Einträge passen nicht in die Suche. Nimm kleinere Ordner, damit nichts fehlt.', 'The search has room for half a million entries. Choose smaller folders, so nothing is missing.'],
  });

  let index = $state.raw<FileIndexState>();
  /** The folders were changed here, and their files are not read yet. */
  let waiting = $state(false);
  $effect(() => live('files', () => call('files_state'), (state) => {
    index = state;
    if (!state.scanning) waiting = false;
  }));

  const chosen = $derived([...new Set(app.settings.files.folders)]);
  const folders = $derived(chosen.length ? chosen : (index?.folders ?? []));
  const busy = $derived(waiting || !!index?.scanning);
  const keys = $derived(hotkeyParts(app.settings.hotkeys.palette, locale.current).join(' '));
  const same = (a: string, b: string) => a.replace(/[\\/]+$/, '').toLowerCase() === b.replace(/[\\/]+$/, '').toLowerCase();
  const isMissing = (path: string) => !busy && !!index?.ready && !index.folders.some((folder) => same(folder, path));

  function when(at: number): string {
    const today = new Date(at).toDateString() === new Date().toDateString();
    const time = { hour: '2-digit', minute: '2-digit' } as const;
    return today ? t('at', { when: formatDate(at, time) }) : t('atDay', { when: formatDate(at, { day: 'numeric', month: 'long', ...time }) });
  }

  async function rescan(): Promise<void> {
    waiting = true;
    await flushSettings();
    if ((await attempt(async () => ((await call('files_rescan')), true))) !== true) waiting = false;
  }
  function change(next: string[]): void {
    patch({ files: { folders: next } });
    void rescan();
  }
  async function add(): Promise<void> {
    const path = await attempt(() => call('pick_file', { kind: 'folder' }));
    if (!path) return;
    if (folders.some((folder) => same(folder, path))) toast(t('known'));
    else change([...folders, path]);
  }
</script>

<Section title={t('title')} hint={keys ? t('hint', { keys }) : t('hintUnset')} id="files">
  <Field label={t('find')} hint={t('findHint')}><Toggle checked={enabled('files')} label={t('find')} onchange={(on) => patch({ modules: { files: on } })} /></Field>
  {#if enabled('files')}
    <div class="state">
      <p role="status">
        {#if index?.ready}<strong>{index.count === 1 ? t('one') : t('count', { n: formatNumber(index.count) })}</strong>{/if}
        {#if busy}{t('reading')}{:else if index}{index.scannedAt ? when(index.scannedAt) : t('soon')}{/if}
      </p>
      <Button disabled={busy} onclick={() => void rescan()}><RotateCw class={busy ? 'turning' : ''} />{t(busy ? 'busy' : 'again')}</Button>
    </div>
    {#if index?.full}<Note tone="warn">{t('full')}</Note>{/if}
  {/if}
</Section>

{#if enabled('files')}
  <Section title={t('folders')} hint={t('foldersHint')} id="search-folders">
    <ul>
      {#each folders as path (path)}
        {const name = $derived(local(folderName(path)))}
        <li>
          <Folder />
          <span><strong>{name}</strong><small class="selectable">{path}</small></span>
          {#if isMissing(path)}<em>{t('missing')}</em>{/if}
          {#if folders.length > 1}<IconButton label={t('remove', { name })} onclick={() => change(folders.filter((folder) => folder !== path))}><X /></IconButton>{/if}
        </li>
      {/each}
    </ul>
    <div class="buttons">
      <Button onclick={() => void add()}><FolderPlus />{t('add')}</Button>
      {#if chosen.length}<Button variant="ghost" onclick={() => change([])}>{t('reset')}</Button>{/if}
    </div>
  </Section>
{/if}

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 14px; min-height: 56px; }
  li + li { border-top: 1px solid var(--line); }
  li > :global(svg) { flex: none; width: 20px; height: 20px; stroke-width: 1.8; color: var(--accent); }
  li span { flex: 1; display: grid; gap: 1px; min-width: 0; }
  li strong { font-weight: 650; }
  small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--muted); }
  em { font-style: normal; font-size: 13px; color: var(--bad); }
  .buttons { display: flex; flex-wrap: wrap; gap: 8px; }
  .state { display: flex; align-items: center; justify-content: space-between; gap: 20px; padding: 12px 14px 12px 18px; border-radius: var(--r-tile); background: var(--hover); }
  .state p { display: grid; gap: 1px; color: var(--muted); font-size: 13.5px; }
  .state strong { color: var(--text); font-size: 15px; font-weight: 650; font-variant-numeric: tabular-nums; }
  @media (prefers-reduced-motion: no-preference) {
    .state :global(.turning) { animation: turn 1.1s linear infinite; }
  }
  @keyframes turn { to { rotate: 1turn; } }
</style>
