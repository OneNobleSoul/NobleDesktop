<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import Shapes from '@lucide/svelte/icons/shapes';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { tick } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt, toast, translated } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import { unsaved } from '$lib/state/unsaved.svelte';
  import type { BoardDoc, BoardInfo } from '$lib/types';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Page from '../../parts/Page.svelte';
  import { closed, follow, OpenBoard } from './openboard.svelte';
  import { paperStyle } from './ink';

  interface Props { onopen: (id: string) => void }
  let { onopen }: Props = $props();
  const t = translator({
    title: ['Pinnwand', 'Board'],
    lead: ['Sammle Bilder, zeichne und hefte Ideen an. Alles bleibt auf deinem PC.', 'Collect pictures, draw and pin ideas. Everything stays on your PC.'],
    new: ['Neue Pinnwand', 'New board'], newName: ['Pinnwand vom {day}', 'Board from {day}'], unnamed: ['Ohne Namen', 'Untitled'], unsaved: ['Nicht gesichert', 'Not saved'],
    open: ['{name} öffnen', 'Open {name}'], name: ['Name der Pinnwand', 'Name of the board'],
    rename: ['{name} umbenennen', 'Rename {name}'], remove: ['{name} löschen', 'Delete {name}'], removed: ['Pinnwand gelöscht', 'Board deleted'], undo: ['Rückgängig', 'Undo'],
    empty: ['Noch keine Pinnwand', 'No board yet'],
    emptyText: ['Für den nächsten Urlaub, das neue Zimmer oder ein Projekt: Leg eine an und wirf alles darauf, was dazu passt.', 'For the next holiday, the new room or a project: create one and throw everything on it that fits.'],
    off: ['Die Pinnwand ist ausgeschaltet', 'The board is switched off'], offText: ['Schalte sie oben rechts ein. Deine Pinnwände sind noch da.', 'Switch it on at the top right. Your boards are still there.'],
    failed: ['Die Pinnwände lassen sich nicht laden: {error}', 'The boards cannot be loaded: {error}'], retry: ['Noch einmal', 'Try again'],
    damaged: ['Pinnwand endgültig löschen?', 'Delete the board for good?'], damagedText: ['Diese Pinnwand lässt sich nicht öffnen. Das Löschen kannst du nicht zurücknehmen.', 'This board cannot be opened. Deleting it cannot be undone.'], damagedYes: ['Löschen', 'Delete'],
  });

  let boards = $state.raw<BoardInfo[]>();
  let error = $state('');
  let renaming = $state('');
  let broken = $state('');
  let field = $state<HTMLInputElement>();
  const nameOf = (info: BoardInfo) => (OpenBoard.kept(info.id) ?? info).name || t('unnamed');

  async function load(): Promise<void> {
    error = '';
    try {
      await closed();
      boards = await call('board_list');
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      error = translated(message) ?? message;
    }
  }
  /** Boards that were left and cannot be saved at the moment. */
  const failing = $derived([...unsaved.values()].some((draft) => draft.kind === 'board' && draft.problem));
  $effect(() => {
    // Again as soon as they are on the disk after all.
    void failing;
    void load();
  });

  const save = (doc: BoardDoc) => attempt(() => call('board_save', { doc }));

  async function create(): Promise<void> {
    const name = t('newName', { day: formatDate(Date.now(), { day: 'numeric', month: 'long' }) });
    const info = await save({ id: '', name, paper: 'glass', createdAt: 0, updatedAt: 0, preview: '', view: { x: 0, y: 0, zoom: 1 }, items: [] });
    if (info) onopen(info.id);
  }
  async function startRename(id: string): Promise<void> {
    renaming = id;
    await tick();
    field?.select();
  }
  async function rename(info: BoardInfo, name: string): Promise<void> {
    if (renaming !== info.id) return;
    renaming = '';
    const kept = OpenBoard.kept(info.id);
    if (name.trim() === (kept ?? info).name) return;
    if (kept) return kept.rename(name);
    const renamed = await follow(attempt(async () => call('board_save', { doc: { ...(await call('board_load', { id: info.id })), name } })));
    // The board stays where it is, or it would slip away below the pointer that is about to open it.
    if (renamed) boards = boards?.map((other) => (other.id === info.id ? renamed : other));
  }
  async function remove(info: BoardInfo): Promise<void> {
    const kept = OpenBoard.kept(info.id);
    // A save under way would bring it back.
    await kept?.flush();
    // Loaded first, so that it can be put back.
    const doc = kept?.dirty ? kept.doc : await call('board_load', { id: info.id }).catch(() => undefined);
    if (!doc) broken = info.id;
    else if (await erase(info.id)) toast(t('removed'), { action: { label: t('undo'), run: () => void save(doc).then(load) } });
  }
  async function erase(id: string): Promise<boolean> {
    const done = await attempt(() => call('board_delete', { id }).then(() => true));
    if (!done) return false;
    OpenBoard.kept(id)?.discard();
    boards = boards?.filter((info) => info.id !== id);
    return true;
  }
</script>

<Page title={t('title')} lead={t('lead')} module="board">
  {#snippet actions()}
    {#if enabled('board') && boards?.length}<Button variant="primary" onclick={() => void create()}><Plus />{t('new')}</Button>{/if}
  {/snippet}
  {#if !enabled('board')}
    <Empty icon={Shapes} title={t('off')} text={t('offText')} />
  {:else if error}
    <p class="failed" role="alert">{t('failed', { error })} <Button size="sm" onclick={() => void load()}>{t('retry')}</Button></p>
  {:else if boards && !boards.length}
    <Empty icon={Shapes} title={t('empty')} text={t('emptyText')}><Button variant="primary" onclick={() => void create()}><Plus />{t('new')}</Button></Empty>
  {:else if boards}
    <ul>
      {#each boards as info (info.id)}
        {const paper = $derived(paperStyle(info.paper, app.settings.appearance.palette))}
        <li>
          <button type="button" class="sheet" aria-label={t('open', { name: nameOf(info) })} style:background-color={paper.background} onclick={() => onopen(info.id)}>
            {#if info.preview}<img src={info.preview} alt="" draggable="false" />{:else}<Shapes color={paper.tone === 'dark' ? '#ffffff' : '#1f2430'} />{/if}
          </button>
          <div class="foot">
            {#if renaming === info.id}
              <input
                bind:this={field} value={(OpenBoard.kept(info.id) ?? info).name} aria-label={t('name')} maxlength={80} spellcheck="false" onblur={(e) => void rename(info, e.currentTarget.value)}
                onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); else if (e.key === 'Escape') renaming = ''; }}
              />
            {:else}
              <strong>{nameOf(info)}</strong>
              {#if OpenBoard.kept(info.id)?.problem}<small class="problem">{t('unsaved')}</small>
              {:else if info.updatedAt}<small>{formatDate(info.updatedAt, { day: 'numeric', month: 'short' })}</small>{/if}
              <span>
                <IconButton label={t('rename', { name: nameOf(info) })} size={28} onclick={() => void startRename(info.id)}><Pencil /></IconButton>
                <IconButton label={t('remove', { name: nameOf(info) })} size={28} onclick={() => void remove(info)}><Trash2 /></IconButton>
              </span>
            {/if}
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</Page>
{#if broken}<Confirm title={t('damaged')} text={t('damagedText')} confirm={t('damagedYes')} danger onconfirm={() => void erase(broken)} onclose={() => (broken = '')} />{/if}

<style>
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 264px), 1fr)); gap: 26px 22px; margin: 0; padding: 0; list-style: none; }
  li { display: grid; gap: 8px; min-width: 0; }
  .sheet {
    display: grid; place-items: center; aspect-ratio: 16 / 10; padding: 0; border: 0; border-radius: var(--r-tile); overflow: hidden;
    box-shadow: 0 0 0 1px var(--line), 0 6px 18px rgb(0 0 0 / 0.14); transition: transform 0.25s var(--ease), box-shadow 0.2s;
  }
  .sheet:hover { transform: translateY(-3px); box-shadow: 0 0 0 1px var(--line), 0 14px 30px rgb(0 0 0 / 0.24); }
  .sheet:focus-visible { outline-offset: 3px; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .sheet :global(svg) { width: 34px; height: 34px; stroke-width: 1.4; opacity: 0.35; }
  .foot { display: flex; align-items: center; gap: 8px; height: 30px; padding-left: 2px; }
  strong { overflow: hidden; font-weight: 650; text-overflow: ellipsis; white-space: nowrap; }
  small { margin-left: auto; color: var(--muted); font-size: 13px; white-space: nowrap; }
  .problem { color: var(--bad); font-weight: 600; }
  span { display: none; margin-left: auto; }
  li:hover span, li:focus-within span { display: flex; }
  li:hover small, li:focus-within small { display: none; }
  @media (hover: none) { span { display: flex; } }
  input { width: 100%; height: 30px; padding: 0 9px; border: 1px solid var(--accent); border-radius: 8px; background: rgb(var(--bg-rgb) / 0.35); font-weight: 650; }
  input:focus { outline: none; }
  .failed { display: flex; align-items: center; gap: 12px; color: var(--muted); }
</style>
