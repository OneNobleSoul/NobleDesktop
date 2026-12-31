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
  import { parseDay } from '$lib/widgets/data/calendar';
  import { useNotes } from '$lib/widgets/data/sources';
  import Empty from '../../parts/Empty.svelte';
  import Cover from './Cover.svelte';
  import { excerpt, findNotes, noteTitle } from './list';
  import NoteEditor from './NoteEditor.svelte';
  import { isPlan } from './plan';
  import StageIcon from './StageIcon.svelte';
  import { stageName } from './stages';

  interface Props { selected: string | undefined }
  let { selected = $bindable() }: Props = $props();

  const t = translator({
    new: ['Neue Notiz', 'New note'],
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
  const list = $derived(findNotes(notes.value, query));
  const current = $derived(notes.value.find((n) => n.id === selected) ?? (selected === undefined ? list[0] : undefined));

  const date = (ms: number) => {
    const today = new Date().toDateString() === new Date(ms).toDateString();
    return formatDate(ms, today ? { hour: '2-digit', minute: '2-digit' } : { day: 'numeric', month: 'short' });
  };
  const planDay = (note: Note) => {
    const day = parseDay(note.day);
    return day && formatDate(day, { weekday: 'short', day: 'numeric', month: 'short' });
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
  /** The week leads to notes that can be far down the list. */
  const reveal = (rows: HTMLElement) => {
    const open = rows.querySelector<HTMLElement>('[aria-current="true"]');
    if (open) rows.scrollTop = open.offsetTop - rows.clientHeight / 2;
  };
</script>

<div class="write">
  <div class="side">
    <div class="tools">
      <TextField bind:value={query} type="search" label={t('search')} placeholder={t('search')} />
      <Button variant="primary" aria-label={t('new')} title={t('new')} onclick={() => void create()}><Plus /></Button>
    </div>
    {#if notes.status === 'error'}<p role="alert">{t('failed', { error: notes.error })}</p>{/if}
    <ul {@attach reveal}>
      {#each list as note (note.id)}
        <li>
          <button type="button" aria-current={note.id === current?.id} onclick={() => (selected = note.id)}>
            <span class="text">
              <strong>{#if note.color}<i style:background={note.color}></i>{/if}<span>{noteTitle(note) || t('untitled')}</span>{#if note.pinned}<Pin aria-label={t('pinned')} />{/if}</strong>
              <small>{#if note.stage !== 'none'}<StageIcon stage={note.stage} label={stageName(note.stage)} />{/if}{planDay(note) || date(note.updatedAt)}<span class="excerpt">{excerpt(note) || (isPlan(note) ? '' : t('noText'))}</span></small>
            </span>
            {#if note.cover}<span class="thumb"><Cover cover={note.cover} width={200} height={125} /></span>{/if}
          </button>
        </li>
      {/each}
    </ul>
    {#if query && !list.length}<p>{t('nothing', { query })}</p>{/if}
  </div>
  {#if current}
    <!-- Without a selection the first of the list is open. An edited note stays open, wherever it moves then. -->
    {#key current.id}<NoteEditor note={current} onedit={() => (selected = current.id)} onremove={remove} />{/key}
  {:else if notes.status === 'ready' && !notes.value.length}
    <Empty icon={NotebookPen} title={t('empty')} text={t('emptyText')}><Button variant="primary" onclick={() => void create()}><Plus />{t('new')}</Button></Empty>
  {/if}
</div>

<style>
  .write { display: grid; grid-template-columns: clamp(250px, 30%, 340px) minmax(0, 1fr); min-height: 0; }
  .side { display: flex; flex-direction: column; gap: 12px; min-height: 0; padding: 16px 16px 0 28px; background: rgb(var(--bg-rgb) / 0.32); }
  .tools { display: flex; gap: 8px; }
  .tools > :global(.field) { flex: 1; min-width: 0; }
  .tools :global(input) { text-overflow: ellipsis; }
  .tools > :global(.btn) { width: 36px; padding: 0; }
  ul { position: relative; min-height: 0; margin: 0 -12px; padding: 0 0 20px; overflow-y: auto; list-style: none; }
  li button { display: flex; align-items: center; gap: 12px; width: 100%; padding: 11px 12px; border: 0; border-radius: var(--r-small); background: transparent; text-align: left; }
  li button:hover { background: var(--hover); }
  li button[aria-current='true'] { background: rgb(var(--accent-rgb) / 0.18); }
  li button:focus-visible { outline-offset: -2px; }
  .text { display: grid; flex: 1; grid-template-columns: minmax(0, 1fr); gap: 3px; min-width: 0; }
  .thumb { position: relative; flex: none; width: 52px; height: 40px; border-radius: min(var(--r-small), 8px); overflow: hidden; }
  strong { display: flex; align-items: center; gap: 8px; font-weight: 650; }
  strong > :global(svg) { flex: none; width: 13px; height: 13px; margin-left: auto; color: var(--accent); }
  strong span, .excerpt { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  i { flex: none; width: 10px; height: 10px; border-radius: 5px; }
  small { display: flex; align-items: center; gap: 6px; color: var(--muted); font-size: 13px; white-space: nowrap; }
  p { color: var(--muted); }
</style>
