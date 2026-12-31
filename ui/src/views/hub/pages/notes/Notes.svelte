<script lang="ts">
  import NotebookPen from '@lucide/svelte/icons/notebook-pen';
  import Pin from '@lucide/svelte/icons/pin';
  import Plus from '@lucide/svelte/icons/plus';
  import Button from '$lib/components/Button.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { items } from '$lib/ipc';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import type { Note } from '$lib/types';
  import { useNotes } from '$lib/widgets/data/sources';
  import Empty from '../../parts/Empty.svelte';
  import { excerpt, findNotes, noteTitle } from './list';
  import NoteEditor from './NoteEditor.svelte';

  const t = translator({
    title: ['Notizen', 'Notes'],
    new: ['Neue Notiz', 'New note'], short: ['Neu', 'New'],
    search: ['Notizen durchsuchen', 'Search notes'],
    untitled: ['Ohne Titel', 'Untitled'],
    noText: ['Noch kein Text', 'No text yet'],
    pinned: ['Angeheftet', 'Pinned'],
    empty: ['Noch keine Notizen', 'No notes yet'],
    emptyText: ['Notizen liegen als Datei auf deinem PC und lassen sich als Widget auf den Desktop legen.', 'Notes are files on your PC and can be placed on the desktop as a widget.'],
    nothing: ['Keine Notiz enthält „{query}“.', 'No note contains “{query}”.'],
    removed: ['Notiz gelöscht', 'Note deleted'], undo: ['Rückgängig', 'Undo'],
    failed: ['Die Notizen lassen sich nicht laden: {error}', 'The notes cannot be loaded: {error}'],
  });

  const store = items('notes');
  const notes = useNotes();
  let query = $state('');
  let selected = $state<string>();
  const list = $derived(findNotes(notes.value, query));
  const current = $derived(notes.value.find((n) => n.id === selected) ?? (selected === undefined ? list[0] : undefined));

  const day = (ms: number) => {
    const today = new Date().toDateString() === new Date(ms).toDateString();
    return formatDate(ms, today ? { hour: '2-digit', minute: '2-digit' } : { day: 'numeric', month: 'short' });
  };

  async function create(): Promise<void> {
    query = '';
    const now = Date.now();
    const note = await attempt(() => store.save({ title: '', body: '', color: '', pinned: false, createdAt: now, updatedAt: now }));
    if (!note) return;
    selected = note.id;
    notes.reload();
  }
  async function remove(note: Note): Promise<boolean> {
    const copy = $state.snapshot(note);
    if (!(await attempt(() => store.remove(note.id).then(() => true)))) return false;
    if (selected === note.id) selected = undefined;
    toast(t('removed'), { action: { label: t('undo'), run: () => void attempt(() => store.save(copy)) } });
    return true;
  }
</script>

<div class="notes">
  <div class="side">
    <header>
      <h1>{t('title')}</h1>
      <Button variant="primary" aria-label={t('new')} onclick={() => void create()}><Plus />{t('short')}</Button>
    </header>
    <TextField bind:value={query} type="search" label={t('search')} placeholder={t('search')} />
    {#if notes.status === 'error'}<p role="alert">{t('failed', { error: notes.error })}</p>{/if}
    <ul>
      {#each list as note (note.id)}
        <li>
          <button type="button" aria-current={note.id === current?.id} onclick={() => (selected = note.id)}>
            <strong>{#if note.color}<i style:background={note.color}></i>{/if}<span>{noteTitle(note) || t('untitled')}</span>{#if note.pinned}<Pin aria-label={t('pinned')} />{/if}</strong>
            <small>{day(note.updatedAt)}<span>{excerpt(note) || t('noText')}</span></small>
          </button>
        </li>
      {/each}
    </ul>
    {#if query && !list.length}<p>{t('nothing', { query })}</p>{/if}
  </div>
  {#if current}
    <!-- Without a selection the first of the list is open. An edited note stays open, wherever it moves then. -->
    {#key current.id}<NoteEditor note={current} onedit={() => (selected = current.id)} onremove={remove} />{/key}
  {:else if notes.status === 'ready'}
    <Empty icon={NotebookPen} title={t('empty')} text={t('emptyText')}><Button variant="primary" onclick={() => void create()}><Plus />{t('new')}</Button></Empty>
  {/if}
</div>

<style>
  .notes { display: grid; grid-template-columns: clamp(250px, 30%, 340px) minmax(0, 1fr); height: 100%; }
  .side { display: grid; grid-template: auto auto minmax(0, 1fr) / minmax(0, 1fr); align-content: start; gap: 14px; min-height: 0; padding: 30px 14px 0 26px; background: rgb(var(--bg-rgb) / 0.32); }
  header { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  h1 { font: 720 28px/1.1 var(--font-display); letter-spacing: -0.015em; }
  ul { margin: 0 -12px; padding: 0 0 20px; overflow-y: auto; list-style: none; }
  li button { display: grid; grid-template-columns: minmax(0, 1fr); gap: 3px; width: 100%; padding: 11px 12px; border: 0; border-radius: var(--r-small); background: transparent; text-align: left; }
  li button:hover { background: var(--hover); }
  li button[aria-current='true'] { background: rgb(var(--accent-rgb) / 0.18); }
  li button:focus-visible { outline-offset: -2px; }
  strong { display: flex; align-items: center; gap: 8px; font-weight: 650; }
  strong > :global(svg) { flex: none; width: 13px; height: 13px; margin-left: auto; color: var(--accent); }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  i { flex: none; width: 10px; height: 10px; border-radius: 5px; }
  small { display: flex; gap: 8px; color: var(--muted); font-size: 13px; white-space: nowrap; }
  p { color: var(--muted); }
</style>
