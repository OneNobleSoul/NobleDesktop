<script lang="ts">
  // One bundle serves every window. The window decides through `?view=`.
  import type { Component } from 'svelte';
  import { logError } from '$lib/errors';
  import { isTauri } from '$lib/ipc';
  import { app, initApp } from '$lib/state/app.svelte';
  import { applyTheme } from '$lib/theme';
  import { refuseDrop } from '$lib/tools/fileDrop';

  const views: Record<string, () => Promise<{ default: Component }>> = {
    hub: () => import('./views/hub/Hub.svelte'),
    desk: () => import('./views/desk/Desk.svelte'),
    den: () => import('./views/overlay/Den.svelte'),
    dock: () => import('./views/dock/Dock.svelte'),
    flyout: () => import('./views/flyout/Flyout.svelte'),
    overlay: () => import('./views/overlay/Overlay.svelte'),
    wallpaper: () => import('./views/wallpaper/Wallpaper.svelte'),
    island: () => import('./views/island/Island.svelte'),
    recorder: () => import('./views/recorder/Recorder.svelte'),
    beside: () => import('./views/beside/Beside.svelte'),
    shot: () => import('./views/shot/Shot.svelte'),
    preview: () => import('./views/Preview.svelte'),
  };

  const params = new URLSearchParams(location.search);
  const view = params.get('view') ?? 'hub';
  const loader = views[view] ?? views.hub!;
  document.documentElement.dataset.view = view;

  const refuse = isTauri ? refuseDrop : undefined;
  const ready = Promise.all([loader(), initApp()]).then(([module]) => module.default);
  // Shown below as well, so the browser does not count it as uncaught.
  ready.catch(logError);

  $effect(() => {
    if (app.ready) applyTheme(app.settings.appearance);
  });
</script>

<svelte:window ondragover={refuse} ondrop={refuse} />

{#await ready then View}
  <View />
{:catch error}
  <pre class="fatal selectable">{String(error?.stack ?? error)}</pre>
{/await}

<style>
  .fatal {
    margin: 0;
    padding: 24px;
    height: 100%;
    overflow: auto;
    background: #1a0f14;
    color: #ffd9e0;
    font: 13px/1.5 ui-monospace, monospace;
    white-space: pre-wrap;
  }
</style>
