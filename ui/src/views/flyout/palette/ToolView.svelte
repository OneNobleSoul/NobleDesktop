<script lang="ts">
  // One tool of the toolbox with its own input, for text that does not fit into the search field.
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import IconButton from '$lib/components/IconButton.svelte';
  import { local, locale, translator } from '$lib/state/i18n.svelte';
  import type { Tool, ToolResult, ToolRow } from '$lib/tools/toolbox';
  import Keys from '../Keys.svelte';
  import Answer from './Answer.svelte';
  import { Copier } from './copy.svelte';

  let { tool, onback }: { tool: Tool; onback: () => void } = $props();
  const t = translator({
    back: ['Zurück zur Suche', 'Back to search'],
    again: ['Neu erzeugen', 'Create again'],
    copy: ['erstes Ergebnis kopieren', 'copy the first result'],
    leave: ['zurück', 'back'],
    ctrl: ['Strg Enter', 'Ctrl Enter'],
  });

  let input = $state('');
  let round = $state(0);
  let result = $state.raw<ToolResult>({ rows: [] });
  let field = $state<HTMLTextAreaElement>();
  let root: HTMLElement;
  const copier = new Copier();
  $effect(() => () => copier.destroy());
  $effect(() => (field ?? root).focus());

  $effect(() => {
    void round;
    let current = true;
    const text = input;
    if (tool.input === 'text' && !text.trim()) {
      result = { rows: [] };
      return;
    }
    // Large texts are only processed once typing pauses.
    const timer = setTimeout(async () => {
      const next = await tool.run(text, { now: Date.now(), locale: locale.current });
      if (current) result = next;
    }, text.length > 20_000 ? 250 : 0);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  const copy = (row: ToolRow, i: number) => void copier.copy(`answer-${i}`, row.copy ?? row.value);
  function keys(e: KeyboardEvent): void {
    const first = result.rows[0];
    if (e.key === 'Escape' || (e.key === 'Backspace' && e.target === field && !input)) onback();
    else if (e.key === 'Enter' && e.ctrlKey && first) copy(first, 0);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section bind:this={root} tabindex="-1" onkeydown={keys} aria-label={local(tool.name)}>
  <header>
    <IconButton label={t('back')} onclick={onback}><ArrowLeft /></IconButton>
    <h2>{local(tool.name)}</h2>
    {#if tool.input !== 'text' && tool.id !== 'time'}<IconButton label={t('again')} onclick={() => round++}><RotateCw /></IconButton>{/if}
  </header>
  {#if tool.input !== 'none'}
    <textarea bind:this={field} bind:value={input} rows={tool.input === 'text' ? 4 : 1} placeholder={local(tool.hint)} aria-label={local(tool.hint)} spellcheck="false"></textarea>
  {/if}
  <div class="results"><Answer {result} copied={copier.done} oncopy={copy} /></div>
  <footer><Keys hints={[{ keys: t('ctrl'), text: t('copy') }, { keys: 'Esc', text: t('leave') }]} /></footer>
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; outline: none; }
  header { display: flex; align-items: center; gap: 10px; padding: 14px 14px 10px; }
  h2 { flex: 1; font: 650 19px/1.2 var(--font-display); }
  textarea { margin: 0 14px 10px; padding: 11px 14px; border: 1px solid var(--line); border-radius: min(var(--radius), 12px); background: var(--hover); font: 500 14px/1.5 'JetBrains Mono Variable', 'Cascadia Code', monospace; resize: none; field-sizing: content; max-height: 180px; min-height: 45px; }
  textarea[rows='4'] { min-height: 108px; }
  textarea:focus { outline: none; border-color: var(--accent); }
  textarea::placeholder { color: var(--muted); font-family: var(--font); }
  .results { flex: 1; min-height: 60px; overflow-y: auto; padding: 0 8px 8px; }
  footer { display: flex; align-items: center; height: 40px; padding: 0 20px; border-top: 1px solid var(--line); }
</style>
