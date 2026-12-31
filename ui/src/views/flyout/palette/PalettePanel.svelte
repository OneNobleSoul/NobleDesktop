<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import { tick } from 'svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { locale, translator } from '$lib/state/i18n.svelte';
  import { instantAnswer } from '$lib/tools/instant';
  import type { Tool, ToolResult } from '$lib/tools/toolbox';
  import { step, type PanelProps } from '../panel';
  import { saveActions } from './actions';
  import Answer from './Answer.svelte';
  import { Copier } from './copy.svelte';
  import { rank, suggest, type PaletteItem } from './items';
  import PaletteRow from './PaletteRow.svelte';
  import { countUse, readUses } from './recents';
  import { Sources } from './sources.svelte';
  import ToolView from './ToolView.svelte';

  let { hide }: PanelProps = $props();

  const t = translator({
    search: ['Suchen, rechnen, umwandeln', 'Search, calculate, convert'],
    results: ['Ergebnisse', 'Results'],
    none: ['Dazu gibt es hier nichts.', 'There is nothing here for that.'],
    try: ['Zum Beispiel', 'For example'],
  });
  const EXAMPLES = { de: ['19 % von 250', '5 mi in km', '0xff', '#6ee7c7', 'sha256 hallo'], en: ['19 % of 250', '5 mi in km', '0xff', '#6ee7c7', 'sha256 hello'] };
  const DEFAULTS = ['action:focus-pomodoro', 'action:focus-toggle', 'action:next-look', 'action:record', 'action:turbo', 'page:looks'];

  let query = $state('');
  let at = $state(0);
  let answer = $state.raw<ToolResult | null>(null);
  let tool = $state.raw<Tool | null>(null);
  let input = $state<HTMLInputElement>();
  let list = $state<HTMLElement>();
  const uses = readUses();
  const copier = new Copier();
  const sources = new Sources((chosen) => (tool = chosen));

  $effect(() => sources.start());
  $effect(() => () => copier.destroy());
  $effect(() => input?.focus());
  $effect(() => {
    const text = query;
    let current = true;
    void instantAnswer(text, { now: Date.now(), locale: locale.current }).then((next) => current && (answer = next));
    return () => (current = false);
  });

  const searching = $derived(query.trim() !== '');
  const hits = $derived(searching ? rank([...sources.items], query, uses, 8) : suggest(sources.items, uses, [...sources.pinnedIds.slice(0, 3), ...DEFAULTS], 7));
  const saves = $derived(searching && !answer ? saveActions(query).map((item) => ({ item, ranges: [] })) : []);
  const rows = $derived([...hits, ...saves]);
  const answers = $derived(answer?.rows.length ?? 0);
  const total = $derived(answers + rows.length);

  async function select(next: number): Promise<void> {
    at = next;
    await tick();
    list?.querySelector('.selected')?.scrollIntoView({ block: 'nearest' });
  }
  async function copyAnswer(i: number): Promise<void> {
    const row = answer?.rows[i];
    if (!row || !(await copier.copy(`answer-${i}`, row.copy ?? row.value))) return;
    // Long enough to read the confirmation.
    setTimeout(hide, 550);
  }
  async function run(item: PaletteItem): Promise<void> {
    countUse(item.id);
    const outcome = await attempt(async () => {
      const value = item.run();
      return value === 'stay' ? value : ((await value), 'done' as const);
    });
    // After an error the palette stays and shows it.
    if (outcome === 'done') hide();
  }
  function keys(e: KeyboardEvent): void {
    const next = step(e, at, total);
    if (next !== null) void select(next);
    else if (e.key === 'Enter' && at < answers) void copyAnswer(at);
    else if (e.key === 'Enter' && rows[at - answers]) void run(rows[at - answers]!.item);
    else return;
    e.preventDefault();
  }
  function example(text: string): void {
    query = text;
    at = 0;
    input?.focus();
  }
</script>

{#if tool}
  <ToolView {tool} onback={() => (tool = null)} />
{:else}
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
      aria-controls="results"
      aria-activedescendant={at < answers ? `answer-${at}` : `hit-${at - answers}`}
      autocomplete="off"
      spellcheck="false"
    />
  </label>
  <div class="list" bind:this={list}>
    {#if answer}
      <div class="answer"><Answer result={answer} selected={at} copied={copier.done} oncopy={(_, i) => void copyAnswer(i)} onselect={(i) => (at = i)} /></div>
    {/if}
    <div id="results" role="listbox" aria-label={t('results')}>
      {#each rows as hit, i (hit.item.id + i)}
        <PaletteRow {hit} id="hit-{i}" selected={at === answers + i} onselect={() => (at = answers + i)} onrun={() => void run(hit.item)} />
      {/each}
    </div>
    {#if searching && !total && !answer}<p class="none">{t('none')}</p>{/if}
  </div>
  {#if !searching}
    <footer>
      <span>{t('try')}</span>
      {#each EXAMPLES[locale.current] as text (text)}
        <button type="button" onclick={() => example(text)}>{text}</button>
      {/each}
    </footer>
  {/if}
{/if}

<style>
  label { display: flex; align-items: center; gap: 14px; flex: none; height: 64px; padding: 0 22px; }
  label :global(svg) { flex: none; width: 22px; height: 22px; color: var(--muted); }
  input { flex: 1; min-width: 0; height: 100%; padding: 0; border: 0; background: transparent; font: 500 22px/1 var(--font-display); outline: none; }
  input::placeholder { color: var(--muted); }
  .list { flex: 1; min-height: 0; max-height: 440px; overflow-y: auto; padding: 0 10px 10px; }
  .answer { margin-bottom: 6px; padding-bottom: 6px; }
  .none { padding: 14px 12px 20px; color: var(--muted); }
  footer { display: flex; align-items: center; gap: 6px; height: 46px; padding: 0 14px 0 22px; border-top: 1px solid var(--line); overflow: hidden; font-size: 13px; white-space: nowrap; }
  footer span { color: var(--muted); margin-right: 4px; }
  footer button { height: 26px; padding: 0 10px; border: 0; border-radius: min(var(--radius), 8px); background: var(--hover); font-weight: 550; }
  footer button:hover { background: var(--press); }
</style>
