<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import { tick, untrack } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call, on } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { locale, translator } from '$lib/state/i18n.svelte';
  import { relativeTime } from '$lib/tools/time';
  import type { ClipEntry } from '$lib/types';
  import Keys from '../Keys.svelte';
  import { step, type PanelProps } from '../panel';
  import SwitchedOff from '../SwitchedOff.svelte';
  import { filterClips, quickIndex, type ClipFilter } from './clips';
  import ClipRow from './ClipRow.svelte';

  let { hide }: PanelProps = $props();

  const t = translator({
    search: ['Zwischenablage durchsuchen', 'Search clipboard'],
    kinds: ['Art', 'Kind'],
    all: ['Alles', 'All'],
    text: ['Text', 'Text'],
    link: ['Links', 'Links'],
    color: ['Farben', 'Colours'],
    code: ['Code', 'Code'],
    image: ['Bilder', 'Images'],
    files: ['Dateien', 'Files'],
    paste: ['einfügen', 'paste'],
    pin: ['anheften', 'pin'],
    remove: ['löschen', 'delete'],
    ctrl: ['Strg', 'Ctrl'],
    del: ['Entf', 'Del'],
    clear: ['Leeren', 'Clear'],
    clearAsk: ['Verlauf leeren? Angeheftetes bleibt.', 'Clear the history? Pinned items stay.'],
    cancel: ['Abbrechen', 'Cancel'],
    emptyTitle: ['Noch nichts kopiert', 'Nothing copied yet'],
    empty: ['Was du kopierst, wartet hier auf dich. Passwörter aus Passwortmanagern werden übergangen.', 'Everything you copy waits here for you. Passwords from password managers are skipped.'],
    noneTitle: ['Nichts gefunden', 'Nothing found'],
    none: ['Versuche ein anderes Wort oder eine andere Art.', 'Try another word or another kind.'],
    failed: ['Der Verlauf lässt sich nicht laden.', 'The history cannot be loaded.'],
    again: ['Erneut versuchen', 'Try again'],
  });
  const FILTERS = ['all', 'text', 'link', 'color', 'code', 'image', 'files'] as const satisfies ClipFilter[];
  const PAGE = 80;

  let query = $state('');
  let filter = $state<ClipFilter>('all');
  let limit = $state(PAGE);
  let clips = $state.raw<ClipEntry[]>();
  let failed = $state(false);
  let at = $state(0);
  let asking = $state(false);
  let list = $state<HTMLElement>();
  let input = $state<HTMLInputElement>();
  const opened = Date.now();

  const shown = $derived(filterClips(clips ?? [], filter));
  const current = $derived(shown[Math.min(at, shown.length - 1)]);

  let request = 0;
  let answered = '';
  /** Stays selected when the order changes, for example after pinning it. */
  let follow: string | undefined;
  async function load(): Promise<void> {
    const own = ++request;
    const wanted = query;
    try {
      // The backend knows no kinds, so a filter needs the whole history.
      const next = await call('clip_list', { query: wanted.trim(), limit: filter === 'all' ? limit : 5000 });
      if (own !== request) return;
      clips = next;
      answered = wanted;
      failed = false;
      const place = shown.findIndex((c) => c.id === follow);
      follow = undefined;
      if (place >= 0) at = place;
    } catch {
      if (own === request) failed = true;
    }
  }
  $effect(() => {
    void [query, filter, limit];
    const timer = setTimeout(() => void load(), untrack(() => clips) ? 60 : 0);
    return () => clearTimeout(timer);
  });
  $effect(() =>
    on('clipboard', () => {
      follow = current?.id;
      void load();
    }),
  );
  $effect(() => {
    if (enabled('clipboard')) input?.focus();
  });

  async function select(next: number): Promise<void> {
    at = next;
    await tick();
    list?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
  }
  function paste(entry: ClipEntry | undefined): void {
    if (!entry) return;
    void attempt(() => call('clip_paste', { id: entry.id }));
    hide();
  }
  const pin = (entry: ClipEntry) => void attempt(() => call('clip_pin', { id: entry.id, pinned: !entry.pinned }));
  const remove = (entry: ClipEntry) => void attempt(() => call('clip_delete', { id: entry.id }));
  function stopAsking(): void {
    asking = false;
    input?.focus();
  }
  function clear(): void {
    stopAsking();
    void attempt(() => call('clip_clear', { keepPinned: true }));
  }

  function keys(e: KeyboardEvent): void {
    const next = step(e, at, shown.length);
    const quick = quickIndex(e, query !== '');
    // Delete first belongs to the text behind the caret.
    const atEnd = input?.selectionStart === query.length && input.selectionEnd === query.length;
    if (next !== null) void select(next);
    else if (quick !== null) paste(shown[quick]);
    // Fast typists press Enter before the results of the last letter are there.
    else if (e.key === 'Enter') void (query === answered ? Promise.resolve() : load()).then(() => paste(current));
    else if (e.ctrlKey && e.key.toLowerCase() === 'p' && current) pin(current);
    else if (e.key === 'Delete' && atEnd && current) {
      // A key held down would empty the history.
      if (!e.repeat) remove(current);
    } else return;
    e.preventDefault();
  }
  function more(e: Event): void {
    const el = e.currentTarget as HTMLElement;
    if (filter === 'all' && (clips?.length ?? 0) >= limit && el.scrollTop + el.clientHeight > el.scrollHeight - 300) limit += PAGE;
  }
</script>

<svelte:window
  onkeydowncapture={(e) => {
    if (!asking || e.key !== 'Escape') return;
    e.preventDefault();
    stopAsking();
  }}
/>

{#snippet message(title: string, text: string, action?: { label: string; run: () => void })}
  <div class="message">
    <h2>{title}</h2>
    <p>{text}</p>
    {#if action}<Button variant="primary" onclick={action.run}>{action.label}</Button>{/if}
  </div>
{/snippet}

{#if !enabled('clipboard')}
  <SwitchedOff module="clipboard" {hide} />
{:else}
  <header>
    <label>
      <Search aria-hidden="true" />
      <input
        bind:this={input}
        bind:value={query}
        oninput={() => (at = 0)}
        onkeydown={keys}
        placeholder={t('search')}
        aria-label={t('search')}
        role="combobox"
        aria-expanded="true"
        aria-controls="clips"
        aria-activedescendant={current ? `clip-${Math.min(at, shown.length - 1)}` : undefined}
        autocomplete="off"
        spellcheck="false"
      />
    </label>
    <div class="filters" role="group" aria-label={t('kinds')}>
      {#each FILTERS as kind (kind)}
        <button type="button" aria-pressed={filter === kind} onclick={() => { filter = kind; at = 0; input?.focus(); }}>{t(kind)}</button>
      {/each}
    </div>
  </header>

  <div class="list" id="clips" bind:this={list} role="listbox" aria-label={t('search')} tabindex="-1" onscroll={more}>
    {#each shown as entry, i (entry.id)}
      <ClipRow
        {entry}
        index={i}
        selected={entry === current}
        age={relativeTime(Math.min(entry.createdAt, opened), opened, locale.current)}
        onselect={() => (at = i)}
        onpaste={() => paste(entry)}
        onpin={() => pin(entry)}
        ondelete={() => remove(entry)}
      />
    {/each}
    {#if failed}{@render message(t('failed'), '', { label: t('again'), run: () => void load() })}
    {:else if clips && !shown.length}
      {#if query.trim() || filter !== 'all'}{@render message(t('noneTitle'), t('none'))}{:else}{@render message(t('emptyTitle'), t('empty'))}{/if}
    {/if}
  </div>

  <footer>
    {#if asking}
      <span class="ask">{t('clearAsk')}</span>
      <Button size="sm" variant="ghost" onclick={stopAsking}>{t('cancel')}</Button>
      <Button size="sm" variant="danger" onclick={clear}>{t('clear')}</Button>
    {:else}
      <Keys hints={[{ keys: 'Enter', text: t('paste') }, { keys: `${t('ctrl')} P`, text: t('pin') }, { keys: t('del'), text: t('remove') }]} />
      {#if clips?.some((c) => !c.pinned)}<Button size="sm" variant="ghost" onclick={() => (asking = true)}>{t('clear')}</Button>{/if}
    {/if}
  </footer>
{/if}

<style>
  header { display: grid; gap: 10px; padding: 14px 14px 10px; }
  label { display: flex; align-items: center; gap: 10px; padding: 0 6px; }
  label :global(svg) { flex: none; width: 18px; height: 18px; color: var(--muted); }
  input { flex: 1; min-width: 0; height: 30px; padding: 0; border: 0; background: transparent; font-size: 17px; outline: none; }
  input::placeholder { color: var(--muted); }
  .filters { display: flex; }
  /* Wide fonts need the space, so the buttons share what is there. */
  .filters button { flex: 0 1 auto; min-width: 0; height: 28px; padding: 0 clamp(4px, 2.2%, 9px); overflow: hidden; text-overflow: ellipsis; border: 0; border-radius: min(var(--radius), 9px); background: transparent; color: var(--muted); font-size: 13px; font-weight: 600; letter-spacing: -0.01em; white-space: nowrap; }
  .filters button:hover { background: var(--hover); color: var(--text); }
  .filters [aria-pressed='true'] { background: var(--press); color: var(--text); }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 2px 8px; outline: none; }
  .message { display: grid; justify-items: start; align-content: center; gap: 6px; min-height: 220px; padding: 24px 32px; }
  .message h2 { font: 650 19px/1.25 var(--font-display); }
  .message p { max-width: 38ch; color: var(--muted); }
  .message :global(button) { margin-top: 10px; }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 8px; height: 46px; padding: 0 10px 0 20px; border-top: 1px solid var(--line); }
  .ask { flex: 1; font-size: 13.5px; }
</style>
