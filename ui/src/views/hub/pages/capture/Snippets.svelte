<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import TextQuote from '@lucide/svelte/icons/text-quote';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { searchSnippets } from '$lib/snippets/search';
  import { decoded, oneLine, snippets, type TextSnippet } from '$lib/snippets/store';
  import { translator } from '$lib/state/i18n.svelte';
  import { useSnippets } from '$lib/widgets/data/sources';
  import Empty from '../../parts/Empty.svelte';
  import { focusNext } from '../../parts/focusRow.svelte';
  import Section from '../../parts/Section.svelte';
  import SnippetEditor from './SnippetEditor.svelte';

  const t = translator({
    title: ['Textbausteine', 'Text snippets'],
    hint: ['Deine Texte und Befehle für die Schnellsuche.', 'Your texts and commands for the quick search.'],
    fresh: ['Neuer Baustein', 'New snippet'],
    search: ['Textbausteine durchsuchen', 'Search text snippets'],
    nothing: ['Kein Baustein passt zu „{query}“.', 'No snippet matches “{query}”.'],
    empty: ['Noch keine Textbausteine', 'No text snippets yet'],
    emptyText: ['Speichere Texte und Befehle, die du oft brauchst. Du findest sie in der Schnellsuche.', 'Save texts and commands you need often. You find them in the quick search.'],
    remove: ['{name} löschen', 'Delete {name}'], removed: ['Baustein gelöscht', 'Snippet deleted'], undo: ['Rückgängig', 'Undo'],
    import: ['Importieren', 'Import'], export: ['Exportieren', 'Export'], exported: ['Gespeichert unter {path}', 'Saved to {path}'],
    imported: ['Hinzugefügt: {n}, schon da: {m}', 'Added: {n}, already there: {m}'], skipped: ['{text}, nicht brauchbar: {n}', '{text}, not usable: {n}'],
    useless: ['In dieser Datei ist kein brauchbarer Baustein.', 'There is no usable snippet in this file.'],
    privacy: ['Textbausteine sind nicht verschlüsselt. Passwörter gehören in einen Passwortmanager.', 'Text snippets are not encrypted. Passwords belong in a password manager.'],
    failed: ['Die Textbausteine lassen sich nicht laden: {error}', 'The text snippets cannot be loaded: {error}'],
  });
  /** A short list needs no search. */
  const SEARCH_FROM = 8;

  const stored = useSnippets();
  const all = $derived(decoded(stored.value));
  let query = $state('');
  const canSearch = $derived(all.length >= SEARCH_FROM);
  const list = $derived(canSearch ? searchSnippets(all, query) : all);
  /** Without a snippet it is a new one. */
  let editing = $state.raw<{ snippet?: TextSnippet } | null>(null);

  let rows = $state<HTMLElement>();
  const leave = focusNext(() => rows, () => list.map(({ id }) => id));
  async function remove(snippet: TextSnippet): Promise<void> {
    leave(snippet.id);
    if (!(await attempt(() => snippets.remove(snippet.id).then(() => true)))) return;
    toast(t('removed'), { action: { label: t('undo'), run: () => void attempt(() => snippets.save(snippet)) } });
  }
  async function load(): Promise<void> {
    const result = await attempt(() => call('snippets_import'));
    if (!result) return;
    const text = t('imported', { n: result.added, m: result.known });
    toast(!result.added && !result.known ? t('useless') : result.skipped ? t('skipped', { text, n: result.skipped }) : text);
  }
  async function write(): Promise<void> {
    const path = await attempt(() => call('snippets_export'));
    if (path) toast(t('exported', { path }));
  }
</script>

<Section title={t('title')} hint={t('hint')} id="snippets">
  {#snippet aside()}{#if all.length}<Button variant="primary" onclick={() => (editing = {})}><Plus />{t('fresh')}</Button>{/if}{/snippet}
  {#if stored.status === 'error'}
    <p role="alert">{t('failed', { error: stored.error })}</p>
  {:else if all.length}
    {#if canSearch}<TextField bind:value={query} type="search" label={t('search')} placeholder={t('search')} />{/if}
    <ul bind:this={rows}>
      {#each list as snippet (snippet.id)}
        <li>
          <button type="button" onclick={() => (editing = { snippet })}><strong>{snippet.title}</strong><small>{oneLine(snippet.text)}</small></button>
          <IconButton label={t('remove', { name: snippet.title })} onclick={() => void remove(snippet)}><Trash /></IconButton>
        </li>
      {/each}
    </ul>
    {#if !list.length}<p>{t('nothing', { query })}</p>{/if}
  {:else if stored.status === 'ready'}
    <Empty icon={TextQuote} title={t('empty')} text={t('emptyText')}><Button variant="primary" onclick={() => (editing = {})}><Plus />{t('fresh')}</Button></Empty>
  {/if}
  {#if stored.status === 'ready'}
    <div class="files">
      <p>{t('privacy')}</p>
      <Button size="sm" onclick={() => void load()}>{t('import')}</Button>
      {#if all.length}<Button size="sm" onclick={() => void write()}>{t('export')}</Button>{/if}
    </div>
  {/if}
</Section>

{#if editing}<SnippetEditor snippet={editing.snippet} onclose={() => (editing = null)} />{/if}

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 8px; }
  li + li { border-top: 1px solid var(--line); }
  li button:first-child { display: grid; flex: 1; min-width: 0; min-height: 54px; align-content: center; padding: 6px 10px; margin-left: -10px; border: 0; border-radius: 10px; background: transparent; text-align: start; }
  li button:first-child:hover { background: var(--hover); }
  strong, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-weight: 600; }
  small { color: var(--muted); font: 500 12.5px/1.6 'JetBrains Mono Variable', 'Cascadia Code', monospace; font-variant-ligatures: none; }
  p { color: var(--muted); }
  .files { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 4px; }
  .files p { flex: 1 1 300px; text-wrap: pretty; }
</style>
