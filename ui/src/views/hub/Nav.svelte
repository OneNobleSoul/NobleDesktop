<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { update, watchUpdate } from '$lib/state/update.svelte';
  import { pages, type PageGroup } from './pages';
  import { hub, open } from './state/hub.svelte';

  const t = translator({
    pages: ['Seiten', 'Pages'],
    search: ['Suchen', 'Search'],
    keys: ['Strg K', 'Ctrl K'],
    style: ['Aussehen', 'Appearance'],
    daily: ['Alltag', 'Every day'],
    system: ['Dein PC', 'Your PC'],
    update: ['Update verfügbar', 'Update available'],
  });
  const groups = ['style', 'daily', 'system'] as const;

  $effect(watchUpdate);

  function step(e: KeyboardEvent): void {
    const delta = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0;
    if (!delta) return;
    const links = [...(e.currentTarget as HTMLElement).querySelectorAll('button')];
    const at = links.indexOf(document.activeElement as HTMLButtonElement);
    if (at < 0) return;
    e.preventDefault();
    links[(at + delta + links.length) % links.length]?.focus();
  }
</script>

{#snippet links(group: PageGroup)}
  {#each pages.filter((p) => p.group === group) as p (p.id)}
    <button type="button" class="link" aria-current={hub.page === p.id ? 'page' : undefined} onclick={() => open(p.id)}>
      <p.icon />
      <span>{local(p.name)}</span>
      {#if p.id === 'about' && update.version}<i role="img" aria-label={t('update')} title={t('update')}></i>{/if}
    </button>
  {/each}
{/snippet}

<nav aria-label={t('pages')}>
  <button type="button" class="search" onclick={() => (hub.searching = true)}>
    <Search />{t('search')}<kbd>{t('keys')}</kbd>
  </button>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="list" onkeydown={step}>
    <div class="scroll">
      {#each groups as group (group)}
        <div class="group"><h2>{t(group)}</h2>{@render links(group)}</div>
      {/each}
    </div>
    <div class="group last">{@render links('app')}</div>
  </div>
</nav>

<style>
  nav { grid-area: nav; display: grid; grid-template: auto minmax(0, 1fr) / minmax(0, 1fr); gap: 10px; min-height: 0; padding: 4px 0 12px 12px; }
  .list { display: flex; flex-direction: column; min-height: 0; padding: 0 10px 0 2px; }
  .scroll { display: flex; flex: 1; flex-direction: column; gap: 14px; min-height: 0; padding: 2px 0; overflow-y: auto; scrollbar-width: none; }
  .group { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1px; }
  .last { padding-top: 8px; box-shadow: 0 -1px var(--line); }
  h2 { padding: 0 10px 4px; font-size: 12px; color: rgb(var(--text-rgb) / 0.66); }
  button { display: flex; align-items: center; gap: 11px; border: 0; border-radius: var(--r-small); background: transparent; text-align: left; }
  button :global(svg) { flex: none; width: 17px; height: 17px; stroke-width: 1.9; }
  .link { position: relative; height: 32px; padding: 0 10px; font-weight: 550; transition: background 0.15s; }
  .link span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .link:hover { background: var(--hover); }
  .link[aria-current] { background: rgb(var(--accent-rgb) / 0.2); font-weight: 700; }
  .link[aria-current] :global(svg) { color: var(--accent); }
  i { position: absolute; top: 5px; left: 22px; width: 9px; height: 9px; border: 1px solid var(--bg); border-radius: 5px; background: var(--accent); }
  .search { height: 34px; margin: 0 12px 0 2px; padding: 0 10px; background: rgb(var(--bg-rgb) / 0.4); box-shadow: inset 0 0 0 1px var(--line); color: rgb(var(--text-rgb) / 0.8); }
  .search:hover { background: rgb(var(--bg-rgb) / 0.6); color: var(--text); }
  kbd { margin-left: auto; font: inherit; font-size: 12px; opacity: 0.75; }
  @media (max-height: 800px) {
    .scroll { gap: 8px; }
    .link { height: 28px; }
    h2 { padding-bottom: 1px; }
  }
</style>
