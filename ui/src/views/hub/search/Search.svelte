<script lang="ts">
  import SearchIcon from '@lucide/svelte/icons/search';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import { returnFocus } from '$lib/components/focus.svelte';
  import { local, locale, translator } from '$lib/state/i18n.svelte';
  import { highlight } from '$lib/tools/fuzzy';
  import { pageDef } from '../pages';
  import { library, loadLooks } from '../pages/looks/library.svelte';
  import { hub, open } from '../state/hub.svelte';
  import { entries, suggestions } from './entries';
  import { find, type Hit } from './find';

  const t = translator({
    label: ['Seiten und Einstellungen suchen', 'Search pages and settings'],
    results: ['Treffer', 'Results'], none: ['Nichts gefunden. Versuch ein anderes Wort.', 'Nothing found. Try another word.'],
    look: ['Look', 'Look'],
  });

  let query = $state('');
  let index = $state(0);
  let dialog: HTMLDialogElement;
  /** See `Modal`. */
  let pressedBeside = false;
  returnFocus();
  let list = $state<HTMLElement>();
  const hits = $derived<Hit[]>(
    query.trim() ? find(query, entries, library.looks, locale.current) : suggestions.map((entry) => ({ type: 'place', entry, name: local(entry.name), ranges: [] })),
  );

  $effect(() => {
    dialog.showModal();
    if (library.state === 'loading') void loadLooks();
    return () => dialog.close();
  });
  $effect(() => {
    list?.children[index]?.scrollIntoView({ block: 'nearest' });
  });

  function go(hit: Hit | undefined): void {
    if (!hit) return;
    if (hit.type === 'look') open('looks', { tab: 'gallery', look: hit.look.id });
    else open(hit.entry.page, { tab: hit.entry.tab, section: hit.entry.section });
  }
  function key(e: KeyboardEvent): void {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step && hits.length) index = (index + step + hits.length) % hits.length;
    else if (e.key === 'Enter') go(hits[index]);
    else return;
    e.preventDefault();
  }
</script>

<dialog
  bind:this={dialog}
  aria-label={t('label')}
  oncancel={(e) => { e.preventDefault(); hub.searching = false; }}
  onpointerdown={(e) => (pressedBeside = e.target === dialog)}
  onclick={(e) => pressedBeside && e.target === dialog && (hub.searching = false)}
>
  <div class="box">
    <label>
      <SearchIcon />
      <!-- svelte-ignore a11y_autofocus -->
      <input
        autofocus bind:value={query} type="text" role="combobox" autocomplete="off" spellcheck="false" placeholder={t('label')} aria-label={t('label')}
        aria-expanded="true" aria-controls="hub-hits" aria-activedescendant={hits.length ? `hub-hit-${index}` : undefined} onkeydown={key} oninput={() => (index = 0)}
      />
    </label>
    <div id="hub-hits" role="listbox" aria-label={t('results')} bind:this={list}>
      {#each hits as hit, i (hit.type === 'look' ? `look-${hit.look.id}` : `${hit.entry.page}/${hit.entry.tab}/${hit.entry.section}/${hit.name}`)}
        {const page = $derived(hit.type === 'place' ? pageDef(hit.entry.page) : null)}
        {const Icon = $derived(page?.icon ?? Sparkles)}
        <button id="hub-hit-{i}" type="button" role="option" tabindex="-1" aria-selected={i === index} onpointermove={() => (index = i)} onclick={() => go(hit)}>
          <Icon />
          <span>{#each highlight(hit.name, hit.ranges) as part, n (n)}{#if part.hit}<b>{part.text}</b>{:else}{part.text}{/if}{/each}</span>
          {#if !page}<small>{t('look')}</small>{:else if local(page.name) !== hit.name}<small>{local(page.name)}</small>{/if}
        </button>
      {/each}
    </div>
    {#if !hits.length}<p role="status">{t('none')}</p>{/if}
  </div>
</dialog>

<style>
  dialog { width: min(620px, 90vw); margin: 11vh auto auto; padding: 0; border: 0; border-radius: min(var(--radius), 20px); background: var(--surface); color: var(--text); box-shadow: 0 30px 90px rgb(0 0 0 / 0.5), 0 0 0 1px var(--line); overflow: hidden; }
  dialog::backdrop { background: rgb(var(--bg-rgb) / 0.55); }
  label { display: flex; align-items: center; gap: 14px; padding: 0 22px; border-bottom: 1px solid var(--line); }
  label > :global(svg) { width: 20px; height: 20px; color: var(--muted); }
  input { flex: 1; height: 62px; border: 0; background: transparent; font-size: 18px; }
  input:focus { outline: none; }
  input::placeholder { color: var(--muted); }
  [role='listbox'] { display: grid; max-height: 56vh; padding: 8px; overflow-y: auto; }
  [role='listbox']:empty { display: none; }
  button { display: flex; align-items: center; gap: 14px; min-height: 44px; padding: 8px 14px; border: 0; border-radius: min(var(--radius), 12px); background: transparent; text-align: left; }
  button[aria-selected='true'] { background: rgb(var(--accent-rgb) / 0.2); }
  button > :global(svg) { flex: none; width: 18px; height: 18px; color: var(--accent); stroke-width: 1.9; }
  span { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; }
  b { font-weight: 750; }
  small { color: var(--muted); font-size: 13px; }
  p { padding: 22px; color: var(--muted); }
</style>
