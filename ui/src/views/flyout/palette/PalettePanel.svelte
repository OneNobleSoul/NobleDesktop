<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import { tick } from 'svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { locale, translator } from '$lib/state/i18n.svelte';
  import { instantAnswer } from '$lib/tools/instant';
  import type { Tool, ToolResult } from '$lib/tools/toolbox';
  import type { FileHit } from '$lib/types';
  import { step, type PanelProps } from '../panel';
  import { Inserter } from '../snippets/insert.svelte';
  import SnippetView from '../snippets/SnippetView.svelte';
  import ActionBar, { type Action } from './ActionBar.svelte';
  import { saveActions, UNDO_LOOK } from './actions';
  import Answer from './Answer.svelte';
  import { Copier } from './copy.svelte';
  import FileRow from './FileRow.svelte';
  import { FILTERS, isDouble, wordsOf, type FileFilter } from './files';
  import { FileSearch, SHORTEST } from './files.svelte';
  import Filters from './Filters.svelte';
  import { distinct, rank, suggest, type Hit, type ItemKind, type PaletteItem } from './items';
  import PaletteRow from './PaletteRow.svelte';
  import { countUse, readUses } from './recents';
  import { Sources } from './sources.svelte';
  import ToolView from './ToolView.svelte';

  type Row = { hit: Hit } | { file: FileHit };

  let { hide }: PanelProps = $props();

  const t = translator({
    search: ['Suchen, rechnen, umwandeln', 'Search, calculate, convert'],
    searchFiles: ['Programme und Dateien suchen, rechnen', 'Find programs and files, calculate'],
    results: ['Ergebnisse', 'Results'],
    try: ['Zum Beispiel', 'For example'],
    copy: ['Kopieren', 'Copy'], open: ['Öffnen', 'Open'], reveal: ['Im Ordner zeigen', 'Show in folder'],
    copyPath: ['Pfad kopieren', 'Copy path'], copied: ['Kopiert', 'Copied'],
    shelve: ['Ablegen', 'Add to shelf'], shelveTitle: ['In die Ablage legen', 'Put it on the file shelf'], shelved: ['Ist abgelegt', 'On the shelf'],
    active: ['Ist aktiv', 'Is active'], undo: ['Rückgängig', 'Undo'],
    short: ['Noch ein Buchstabe', 'One more letter'],
    reading: ['Deine Dateien kommen gleich dazu. Die Ordner werden gerade eingelesen.', 'Your files will show up in a moment. The folders are being read right now.'],
  });
  const verb = translator({
    window: ['Hinwechseln', 'Switch to it'], app: ['Starten', 'Start'], look: ['Anwenden', 'Apply'], page: ['Öffnen', 'Open'],
    action: ['Ausführen', 'Run'], tool: ['Öffnen', 'Open'], save: ['Merken', 'Save'], snippet: ['Einfügen', 'Insert'],
  } satisfies Record<ItemKind, [string, string]>);
  const none = translator({
    all: ['Dazu gibt es hier nichts.', 'There is nothing here for that.'],
    files: ['Keine Datei heißt so.', 'No file has this name.'], folder: ['Kein Ordner heißt so.', 'No folder has this name.'],
    image: ['Kein Bild heißt so.', 'No picture has this name.'], video: ['Kein Video heißt so.', 'No video has this name.'],
    audio: ['Keine Musik heißt so.', 'No music has this name.'], document: ['Kein Dokument heißt so.', 'No document has this name.'],
  } satisfies Record<FileFilter, [string, string]>);
  const EXAMPLES = { de: ['19 % von 250', '5 mi in km', '0xff', '#6ee7c7', 'sha256 hallo'], en: ['19 % of 250', '5 mi in km', '0xff', '#6ee7c7', 'sha256 hello'] };
  const DEFAULTS = ['action:focus-pomodoro', 'action:focus-toggle', 'action:next-look', 'action:record', 'action:turbo', 'page:looks'];

  /** The web view would print or save the page. */
  const BROWSER_KEYS = ['Ctrl+P', 'Ctrl+S'];

  let query = $state('');
  let filter = $state<FileFilter>('all');
  /** Name of the selected row, see `order`. Without one it is the first. */
  let chosen = $state<string | null>(null);
  let instant = $state.raw<ToolResult | null>(null);
  let tool = $state.raw<Tool | null>(null);
  let input = $state<HTMLInputElement>();
  let list = $state<HTMLElement>();
  /** Path of the file that was put on the shelf last. */
  let shelved = $state('');
  /** Entry that has just changed the look. */
  let applied = $state<string | null>(null);
  const uses = readUses();
  const copier = new Copier();
  const inserter = new Inserter(() => hide());
  const sources = new Sources((chosen) => (tool = chosen), (snippet, how) => inserter.start(snippet, how));
  const files = new FileSearch();

  $effect(() => sources.start());
  $effect(() => files.start());
  $effect(() => () => {
    copier.destroy();
    inserter.destroy();
  });
  $effect(() => input?.focus());
  $effect(() => {
    const text = query;
    let current = true;
    void instantAnswer(text, { now: Date.now(), locale: locale.current }).then((next) => current && (instant = next));
    return () => (current = false);
  });
  $effect(() => {
    // A new scan may know more.
    void files.scannedAt;
    files.find(query, filter);
  });

  const searching = $derived(query.trim() !== '');
  const mixed = $derived(filter === 'all');
  const reading = $derived(enabled('files') && files.index?.ready === false);
  const answer = $derived(mixed ? instant : null);
  const words = $derived(wordsOf(query));
  const hits = $derived.by((): Hit[] => {
    if (!searching) return suggest(sources.items, uses, [...sources.pinnedIds.slice(0, 3), ...DEFAULTS], 7);
    return mixed ? rank([...sources.items], query, uses, files.hits.length ? 6 : 8) : [];
  });
  const found = $derived.by((): FileHit[] => {
    if (!searching || !mixed) return searching ? files.hits : [];
    const programs = new Set(hits.filter((h) => h.item.kind === 'app').map((h) => h.item.name.toLowerCase()));
    return files.hits.filter((file) => !isDouble(file, programs)).slice(0, 12);
  });
  const filterable = $derived(searching && (!mixed || found.length > 0));
  const rows = $derived.by((): Row[] => {
    const last = (hit: Hit) => found.length > 0 && !!hit.weak;
    return [
      ...hits.filter((hit) => !last(hit)).map((hit) => ({ hit })),
      ...found.map((file) => ({ file })),
      ...hits.filter(last).map((hit) => ({ hit })),
      ...(searching && mixed && !answer ? saveActions(query).map((item) => ({ hit: { item, ranges: [] } })) : []),
    ];
  });
  const answers = $derived(answer?.rows.length ?? 0);
  const order = $derived([
    ...Array.from({ length: answers }, (_, i) => `answer:${i}`),
    ...distinct(rows.map((row) => ('hit' in row ? row.hit.item.id : `file:${row.file.path}`))),
  ]);
  const at = $derived(chosen === null ? 0 : Math.max(0, order.indexOf(chosen)));

  async function select(next: number): Promise<void> {
    chosen = order[next] ?? null;
    await tick();
    list?.querySelector('.selected')?.scrollIntoView({ block: 'nearest' });
  }
  async function copyAnswer(i: number): Promise<void> {
    const row = answer?.rows[i];
    if (!row || !(await copier.copy(`answer-${i}`, row))) return;
    // Long enough to read the confirmation.
    setTimeout(hide, 550);
  }
  async function run(item: PaletteItem, work: PaletteItem['run'] = item.run): Promise<void> {
    if (item.kind === 'look' && item.id === applied) return hide();
    countUse(item.id);
    const outcome = await attempt(async () => ((await work()) === 'stay' ? 'stay' : 'done'));
    // After an error the palette stays and shows it.
    if (outcome !== 'done') return;
    if (!item.changesLook || item.id === UNDO_LOOK) return hide();
    applied = chosen = item.id;
  }
  async function undoLook(): Promise<void> {
    if (await attempt(() => call('undo_look'))) applied = null;
  }

  /** After a file vanished from the list the one below is selected. */
  async function use(file: FileHit, work: () => Promise<unknown>): Promise<boolean> {
    const next = order[at + 1] ?? order[at - 1] ?? null;
    const worked = await files.act(file, work);
    if (!worked && !files.hits.includes(file)) chosen = next;
    return worked;
  }
  const open = async (file: FileHit) => (await use(file, () => call('file_open', { path: file.path }))) && hide();
  const reveal = async (file: FileHit) => (await use(file, () => call('reveal_path', { path: file.path }))) && hide();
  async function copyPath({ path }: FileHit): Promise<void> {
    if (await copier.copy(path, { label: '', value: path })) setTimeout(hide, 550);
  }
  async function shelve(file: FileHit): Promise<void> {
    if (await use(file, () => files.shelve(file))) shelved = file.path;
  }

  const actions = $derived.by((): Action[] => {
    if (at < answers) return [{ keys: 'Enter', label: t('copy'), run: () => void copyAnswer(at) }];
    const row = rows[at - answers];
    if (!row) return [];
    if ('hit' in row) {
      const { item } = row.hit;
      const active = item.id === applied;
      const { second } = item;
      return [
        { keys: 'Enter', label: verb(item.kind), done: (active && t('active')) || (item.id === `snippet:${inserter.copied}` && t('copied')), run: () => void run(item) },
        ...(second ? [{ keys: 'Ctrl+Enter', label: second.label, run: () => void run(item, second.run) }] : []),
        ...(active ? [{ keys: 'Ctrl+Z', label: t('undo'), run: () => void undoLook() }] : []),
      ];
    }
    const { file } = row;
    return [
      { keys: 'Enter', label: t('open'), run: () => void open(file) },
      { keys: 'Ctrl+Enter', label: t('reveal'), run: () => void reveal(file) },
      { keys: 'Ctrl+P', label: t('copyPath'), done: copier.done === file.path && t('copied'), run: () => void copyPath(file) },
      ...(enabled('shelf') ? [{ keys: 'Ctrl+S', label: t('shelve'), title: t('shelveTitle'), done: shelved === file.path && t('shelved'), run: () => void shelve(file) }] : []),
    ];
  });
  let waiting = false;
  async function act(keys: string): Promise<void> {
    if (waiting) return;
    const row = rows[at - answers];
    // The files may still belong to the text before the last key, and right after opening the programs
    // are missing. Both go before these rows.
    const mayMove = !row || 'file' in row || (chosen === null && (row.hit.weak || row.hit.item.kind === 'save'));
    if (at >= answers && mayMove) {
      const text = query;
      waiting = true;
      await Promise.all([sources.settled, files.settled()]);
      waiting = false;
      // The key was meant for what was there when it was pressed.
      if (!input || query !== text) return;
    }
    // While the folders are being read, this can be the name of a file that is not known yet.
    const next = rows[at - answers];
    if (chosen === null && reading && next && 'hit' in next && next.hit.item.changesLook) return;
    (actions.find((a) => a.keys === keys) ?? (keys.endsWith('Enter') ? actions[0] : undefined))?.run();
  }

  function show(next: FileFilter): void {
    filter = next;
    chosen = null;
    list?.scrollTo({ top: 0 });
  }
  /** Tab moves on, Ctrl with a number chooses. Null when the key is not for the filters. */
  function filterFor(e: KeyboardEvent): FileFilter | null {
    if (!filterable || e.altKey) return null;
    if (e.key === 'Tab' && !e.ctrlKey) return FILTERS[(FILTERS.indexOf(filter) + (e.shiftKey ? -1 : 1) + FILTERS.length) % FILTERS.length]!;
    const digit = e.ctrlKey && /^(?:Digit|Numpad)(\d)$/.exec(e.code);
    return (digit && FILTERS[+digit[1]! - 1]) || null;
  }
  function keys(e: KeyboardEvent): void {
    const next = step(e, at, order.length);
    const wanted = filterFor(e);
    const combination = [e.ctrlKey && 'Ctrl', e.shiftKey && 'Shift', e.key.length === 1 ? e.key.toUpperCase() : e.key].filter(Boolean).join('+');
    if (next !== null) void select(next);
    else if (wanted) show(wanted);
    else if (e.key === 'Enter' || actions.some((a) => a.keys === combination)) {
      // A key held down must not act on what comes after a closed or vanished entry.
      if (!e.repeat) void act(combination);
    } else if (!BROWSER_KEYS.includes(combination)) return;
    e.preventDefault();
  }
  function type(e: Event & { currentTarget: HTMLInputElement }): void {
    chosen = null;
    if (!e.currentTarget.value.trim()) filter = 'all';
  }
  function example(text: string): void {
    query = text;
    chosen = null;
    input?.focus();
  }
</script>

{#if tool}
  <ToolView {tool} onback={() => (tool = null)} />
{:else if inserter.filling}
  <SnippetView {inserter} filling={inserter.filling} />
{:else}
  <label>
    <Search aria-hidden="true" />
    <input
      bind:this={input}
      bind:value={query}
      oninput={type}
      onkeydown={keys}
      placeholder={t(enabled('files') ? 'searchFiles' : 'search')}
      aria-label={t('search')}
      role="combobox"
      aria-expanded="true"
      aria-controls="results"
      aria-activedescendant={at < answers ? `answer-${at}` : `hit-${at - answers}`}
      autocomplete="off"
      spellcheck="false"
    />
  </label>
  {#if filterable}<Filters value={filter} onchange={show} />{/if}
  <div class="list" bind:this={list}>
    {#if answer}
      <div class="answer"><Answer result={answer} selected={at} copied={copier.done} oncopy={(_, i) => void copyAnswer(i)} onselect={(i) => (chosen = order[i] ?? null)} /></div>
    {/if}
    <div id="results" role="listbox" aria-label={t('results')}>
      {#each rows as row, i (order[answers + i])}
        {const common = $derived({ id: `hit-${i}`, selected: at === answers + i, onselect: () => (chosen = order[answers + i] ?? null) })}
        {#if 'hit' in row}<PaletteRow hit={row.hit} {...common} onrun={() => void run(row.hit.item)} />
        {:else}<FileRow file={row.file} {words} searched={files.index?.folders ?? []} {...common} onrun={() => void open(row.file)} ondrag={() => void use(row.file, () => files.drag(row.file))} />{/if}
      {/each}
    </div>
    {#if searching && !order.length && !answer}<p class="none" role="status">{mixed || query.trim().length >= SHORTEST ? none(filter) : t('short')}</p>{/if}
    {#if searching && reading}<p class="none" role="status">{t('reading')}</p>{/if}
  </div>
  {#if !searching && !applied}
    <footer>
      <span>{t('try')}</span>
      {#each EXAMPLES[locale.current] as text (text)}
        <button type="button" onclick={() => example(text)}>{text}</button>
      {/each}
    </footer>
  {:else if actions.length}<ActionBar {actions} />{/if}
{/if}

<style>
  label { display: flex; align-items: center; gap: 14px; flex: none; height: 64px; padding: 0 22px; }
  label :global(svg) { flex: none; width: 22px; height: 22px; color: var(--muted); }
  input { flex: 1; min-width: 0; height: 100%; padding: 0; border: 0; background: transparent; font: 500 22px/1 var(--font-display); outline: none; }
  input::placeholder { color: var(--muted); }
  .list { flex: 1; min-height: 0; max-height: 440px; overflow-y: auto; padding: 0 10px 10px; }
  .answer { margin-bottom: 6px; padding-bottom: 6px; }
  .none { padding: 14px 12px 18px; color: var(--muted); }
  footer { display: flex; align-items: center; gap: 6px; height: 46px; padding: 0 14px 0 22px; border-top: 1px solid var(--line); overflow: hidden; font-size: 13px; white-space: nowrap; }
  footer span { color: var(--muted); margin-right: 4px; }
  footer button { height: 26px; padding: 0 10px; border: 0; border-radius: min(var(--radius), 8px); background: var(--hover); font-weight: 550; }
  footer button:hover { background: var(--press); }
</style>
