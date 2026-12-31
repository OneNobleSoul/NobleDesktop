<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Pin from '@lucide/svelte/icons/pin';
  import Plus from '@lucide/svelte/icons/plus';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call, items } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { formatBytes, translator } from '$lib/state/i18n.svelte';
  import { onFileDrop } from '$lib/tools/fileDrop';
  import type { ShelfItem } from '$lib/types';
  import type { PanelProps } from '../panel';
  import SwitchedOff from '../SwitchedOff.svelte';
  import { nextTile, select, type Selection } from './files';
  import ShelfTile from './ShelfTile.svelte';

  let { hide, pinned, setPinned }: PanelProps = $props();

  const t = translator({
    title: ['Ablage', 'Shelf'],
    keep: ['Offen lassen', 'Keep open'],
    add: ['Datei hinzufügen', 'Add a file'],
    emptyTitle: ['Leg hier Dateien ab', 'Put files here'],
    empty: [
      'Zieh Dateien aus dem Explorer in dieses Fenster oder auf das Dock. Später ziehst du sie dorthin, wo du sie brauchst. Die Originale bleiben, wo sie sind.',
      'Drag files from the Explorer into this window or onto the dock. Later you drag them to where you need them. The originals stay where they are.',
    ],
    drop: ['Loslassen zum Ablegen', 'Release to put here'],
    open: ['Öffnen', 'Open'],
    reveal: ['Im Ordner zeigen', 'Show in folder'],
    remove: ['Entfernen', 'Remove'],
    one: ['1 Datei', '1 file'],
    many: ['{n} Dateien', '{n} files'],
    selected: ['{n} ausgewählt', '{n} selected'],
    missing: ['{n} nicht mehr da', '{n} no longer there'],
    tidy: ['Aufräumen', 'Tidy up'],
    failed: ['Die Ablage lässt sich nicht laden.', 'The shelf cannot be loaded.'],
  });
  const COLUMNS = 4;
  const shelf = items('shelf');

  let list = $state.raw<ShelfItem[]>();
  let failed = $state(false);
  let selection = $state.raw<Selection>({ ids: new Set(), anchor: null });
  let over = $state(false);
  let grid = $state<HTMLElement>();

  const chosen = $derived((list ?? []).filter((i) => selection.ids.has(i.id)));
  const missing = $derived((list ?? []).filter((i) => !i.exists));
  const size = $derived((list ?? []).reduce((n, i) => n + i.size, 0));

  async function load(): Promise<void> {
    try {
      list = (await shelf.list()).sort((a, b) => b.addedAt - a.addedAt);
      failed = false;
    } catch {
      failed = true;
    }
  }
  $effect(() => {
    void load();
    return shelf.onChange(() => void load());
  });
  $effect(() => onFileDrop({ hover: (on) => (over = on), drop: (paths) => void attempt(() => call('shelf_add', { paths })) }));

  async function pick(): Promise<void> {
    // The dialog takes the focus, which would close the shelf.
    setPinned(true);
    const path = await attempt(() => call('pick_file', { kind: 'any' }));
    if (path) await attempt(() => call('shelf_add', { paths: [path] }));
  }
  const open = (list: ShelfItem[]) => {
    for (const item of list.filter((i) => i.exists)) void attempt(() => call('shelf_open', { id: item.id }));
    if (!pinned) hide();
  };
  const remove = (gone: ShelfItem[]) => void attempt(async () => void (await Promise.all(gone.map((i) => shelf.remove(i.id)))));
  function drag(item: ShelfItem): void {
    if (!selection.ids.has(item.id)) selection = { ids: new Set([item.id]), anchor: item.id };
    const ids = chosen.filter((i) => i.exists).map((i) => i.id);
    if (ids.length) void attempt(() => call('shelf_drag', { ids }));
  }

  function keys(e: KeyboardEvent): void {
    const all = list ?? [];
    const tiles = [...(grid?.children ?? [])] as HTMLElement[];
    const at = tiles.indexOf(document.activeElement as HTMLElement);
    const next = nextTile(e.key, at, all.length, COLUMNS);
    if (next !== null) {
      tiles[next]?.focus();
      if (all[next] && !e.ctrlKey) selection = select(all.map((i) => i.id), selection, all[next].id, { toggle: false, range: e.shiftKey });
    } else if (e.key === 'Enter' && chosen.length) open(chosen);
    else if (e.key === 'Delete' && chosen.length) {
      if (!e.repeat) remove(chosen);
    } else if (e.ctrlKey && e.key.toLowerCase() === 'a') selection = { ids: new Set(all.map((i) => i.id)), anchor: all[0]?.id ?? null };
    else return;
    e.preventDefault();
  }
</script>

{#if !enabled('shelf')}
  <SwitchedOff module="shelf" {hide} />
{:else}
  <header>
    <h1>{t('title')}</h1>
    <IconButton label={t('add')} onclick={() => void pick()}><Plus /></IconButton>
    <IconButton label={t('keep')} active={pinned} aria-pressed={pinned} onclick={() => setPinned(!pinned)}><Pin /></IconButton>
  </header>

  <div class={['body', { over }]}>
    {#if failed}
      <p class="message" role="alert">{t('failed')}</p>
    {:else if list && !list.length}
      <div class="message">
        <h2>{t('emptyTitle')}</h2>
        <p>{t('empty')}</p>
      </div>
    {:else}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div
        class="grid"
        bind:this={grid}
        style:--columns={COLUMNS}
        role="listbox"
        aria-label={t('title')}
        aria-multiselectable="true"
        tabindex="-1"
        onkeydown={keys}
        onclick={(e) => e.target === grid && (selection = { ids: new Set(), anchor: null })}
      >
        {#each list ?? [] as item (item.id)}
          <ShelfTile
            {item}
            selected={selection.ids.has(item.id)}
            onpick={(e) => (selection = select((list ?? []).map((i) => i.id), selection, item.id, { toggle: e.ctrlKey, range: e.shiftKey }))}
            onopen={() => open([item])}
            ondrag={() => drag(item)}
          />
        {/each}
      </div>
    {/if}
    {#if over}<p class="drop">{t('drop')}</p>{/if}
  </div>

  {#if list?.length}
    <footer>
      {#if chosen.length}
        <span>{t('selected', { n: chosen.length })}</span>
        {#if chosen.length === 1 && chosen[0]?.exists}
          <IconButton label={t('reveal')} onclick={() => void attempt(() => call('shelf_reveal', { id: chosen[0]!.id }))}><FolderOpen /></IconButton>
        {/if}
        {#if chosen.some((i) => i.exists)}<Button size="sm" onclick={() => open(chosen)}>{t('open')}</Button>{/if}
        <Button size="sm" onclick={() => remove(chosen)}>{t('remove')}</Button>
      {:else}
        <span>{list.length === 1 ? t('one') : t('many', { n: list.length })}{size ? `, ${formatBytes(size)}` : ''}</span>
        {#if missing.length}
          <span class="gone">{t('missing', { n: missing.length })}</span>
          <Button size="sm" onclick={() => remove(missing)}>{t('tidy')}</Button>
        {/if}
      {/if}
    </footer>
  {/if}
{/if}

<style>
  header { display: flex; align-items: center; gap: 2px; padding: 14px 12px 8px 22px; }
  h1 { flex: 1; font: 650 21px/1.2 var(--font-display); }
  .body { position: relative; flex: 1; display: grid; min-height: 0; }
  .grid { display: grid; grid-template-columns: repeat(var(--columns), minmax(0, 1fr)); align-content: start; gap: 4px; padding: 4px 12px 12px; overflow-y: auto; outline: none; }
  .message { display: grid; align-content: center; justify-items: start; gap: 8px; padding: 0 32px 40px; color: var(--muted); }
  .message h2 { font: 650 19px/1.25 var(--font-display); color: var(--text); }
  .message p { max-width: 42ch; }
  .drop {
    position: absolute; inset: 4px 12px 12px; display: grid; place-items: center; border: 2px dashed var(--accent); border-radius: min(var(--radius), 14px);
    background: rgb(var(--surface-rgb) / 0.88); font: 650 18px/1.2 var(--font-display); pointer-events: none;
  }
  .over .grid { visibility: hidden; }
  footer { display: flex; align-items: center; gap: 8px; min-height: 48px; padding: 0 12px 0 22px; border-top: 1px solid var(--line); font-size: 13.5px; }
  footer span:first-child { flex: 1; color: var(--muted); font-variant-numeric: tabular-nums; }
  .gone { color: var(--muted); }
</style>
