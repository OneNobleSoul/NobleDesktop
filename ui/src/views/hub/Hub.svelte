<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Toaster from '$lib/components/Toaster.svelte';
  import { belowDock } from '$lib/glass/screen';
  import { on } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { watchWorkArea } from '$lib/state/env.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Backdrop from './Backdrop.svelte';
  import Nav from './Nav.svelte';
  import { isPage, pageDef } from './pages';
  import { announceDownloads } from './pages/downloads/announce';
  import { hub, open } from './state/hub.svelte';
  import { watchVisuals } from './state/visuals.svelte';
  import TitleBar from './TitleBar.svelte';
  import Unsaved from './Unsaved.svelte';

  const t = translator({
    failed: ['Diese Seite lässt sich gerade nicht laden.', 'This page cannot be loaded right now.'],
    reload: ['Neu laden', 'Reload'],
  });

  const params = new URLSearchParams(location.search);
  const first = params.get('page');
  if (isPage(first)) open(first, { tab: params.get('tab') ?? undefined });

  let sheet = $state<HTMLElement>();
  const page = $derived(pageDef(hub.page).load());
  /** Maximized, only the background reaches below a floating dock. */
  const covered = $derived(hub.maximized ? belowDock(app.env.monitors, app.env.workAreas) : [0, 0, 0, 0]);

  watchWorkArea();
  $effect(watchVisuals);
  $effect(announceDownloads);
  $effect(() => on('hub:page', ({ page, tab }) => open(page, { tab: tab ?? undefined })));
  $effect(() => {
    // A new page starts at the top, unless the search asked for a section.
    if (hub.page && !hub.section) sheet?.scrollTo(0, 0);
  });

  function keys(e: KeyboardEvent): void {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'k' && app.settings.onboarded) {
      e.preventDefault();
      hub.searching = !hub.searching;
    }
  }
</script>

<svelte:window onkeydown={keys} />

<div class="hub" style:padding={covered.map((px) => `${px}px`).join(' ')} style:--below-dock="{covered[2]}px">
  <Backdrop />
  <TitleBar />
  {#if app.settings.onboarded}
    <Nav />
    <main bind:this={sheet}>
      {#await page then { default: View }}
        <View />
      {:catch}
        <div class="failed" role="alert">
          <p>{t('failed')}</p>
          <Button onclick={() => location.reload()}>{t('reload')}</Button>
        </div>
      {/await}
    </main>
    {#if hub.searching}
      {#await import('./search/Search.svelte') then { default: Search }}<Search />{/await}
    {/if}
  {:else}
    {#await import('./onboarding/Onboarding.svelte') then { default: Onboarding }}<Onboarding />{/await}
  {/if}
  <Unsaved />
  <Toaster />
</div>

<style>
  .hub {
    --r-small: min(var(--radius), 10px);
    --r-tile: min(var(--radius), 14px);
    --r-sheet: min(var(--radius), 22px);
    --sheet: rgb(var(--surface-rgb) / 0.95);
    --bad: color-mix(in srgb, #e2485c 72%, var(--text));
    --warn: color-mix(in srgb, #e39a1f 68%, var(--text));
    position: relative;
    display: grid;
    grid-template: 'title title' 44px 'nav sheet' minmax(0, 1fr) / 224px minmax(0, 1fr);
    height: 100%;
    background: var(--bg);
    isolation: isolate;
    font-variant-ligatures: no-common-ligatures;
    overflow: hidden;
  }
  .hub > :global(:not(.backdrop)) { position: relative; }
  .hub > :global(.stack) { position: fixed; bottom: calc(20px + var(--below-dock)); }
  /* A switch keeps its size when the text next to it is long. */
  main {
    grid-area: sheet;
    margin: 0 10px 10px 0;
    border-radius: var(--r-sheet);
    background: var(--sheet);
    overflow: hidden auto;
    container: sheet / inline-size;
  }
  .failed { display: grid; place-content: center; justify-items: center; gap: 16px; height: 100%; color: var(--muted); }
</style>
