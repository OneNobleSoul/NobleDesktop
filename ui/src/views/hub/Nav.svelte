<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { pages, type PageGroup } from './pages';
  import { hub, open } from './state/hub.svelte';

  const t = translator({
    pages: ['Seiten', 'Pages'],
    search: ['Suchen', 'Search'],
    keys: ['Strg K', 'Ctrl K'],
    style: ['Aussehen', 'Appearance'],
    daily: ['Alltag', 'Every day'],
    system: ['Dein PC', 'Your PC'],
  });
  const groups: PageGroup[] = ['style', 'daily', 'system', 'app'];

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

<nav aria-label={t('pages')}>
  <button type="button" class="search" onclick={() => (hub.searching = true)}>
    <Search />{t('search')}<kbd>{t('keys')}</kbd>
  </button>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="list" onkeydown={step}>
    {#each groups as group (group)}
      <div class={['group', { last: group === 'app' }]}>
        {#if group !== 'app'}<h2>{t(group)}</h2>{/if}
        {#each pages.filter((p) => p.group === group) as p (p.id)}
          <button type="button" class="link" aria-current={hub.page === p.id ? 'page' : undefined} onclick={() => open(p.id)}>
            <p.icon />
            <span>{local(p.name)}</span>
          </button>
        {/each}
      </div>
    {/each}
  </div>
</nav>

<style>
  nav { grid-area: nav; display: grid; grid-template-rows: auto minmax(0, 1fr); gap: 10px; min-height: 0; padding: 4px 0 12px 12px; }
  .list { display: flex; flex-direction: column; gap: 14px; overflow-y: auto; padding: 2px 10px 2px 2px; scrollbar-width: none; }
  .group { display: grid; gap: 1px; }
  .last { margin-top: auto; }
  h2 { padding: 0 10px 4px; font-size: 12px; color: rgb(var(--text-rgb) / 0.66); }
  button { display: flex; align-items: center; gap: 11px; border: 0; border-radius: var(--r-small); background: transparent; text-align: left; }
  button :global(svg) { flex: none; width: 17px; height: 17px; stroke-width: 1.9; }
  .link { height: 32px; padding: 0 10px; font-weight: 550; transition: background 0.15s; }
  .link span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .link:hover { background: var(--hover); }
  .link[aria-current] { background: rgb(var(--accent-rgb) / 0.2); font-weight: 700; }
  .link[aria-current] :global(svg) { color: var(--accent); }
  .search { height: 34px; margin: 0 12px 0 2px; padding: 0 10px; background: rgb(var(--bg-rgb) / 0.4); box-shadow: inset 0 0 0 1px var(--line); color: rgb(var(--text-rgb) / 0.8); }
  .search:hover { background: rgb(var(--bg-rgb) / 0.6); color: var(--text); }
  kbd { margin-left: auto; font: inherit; font-size: 12px; opacity: 0.75; }
  @media (max-height: 800px) {
    .list { gap: 8px; }
    .link { height: 29px; }
    h2 { padding-bottom: 1px; }
  }
</style>
