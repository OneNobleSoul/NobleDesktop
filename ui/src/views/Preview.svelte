<script lang="ts">
  // The whole desktop on one page, made of the real views. For screenshots, tests and the online demo.
  import { untrack } from 'svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call, on, type Events } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import { hasDock } from '$lib/tools/screens';
  import type { FlyoutId, HotkeyAction, HubPage } from '$lib/types';
  import Desk from './desk/Desk.svelte';
  import Dock from './dock/Dock.svelte';
  import { MARGIN, metrics } from './dock/layout';
  import Flyout from './flyout/Flyout.svelte';
  import { maximizedOf } from './hub/pages/dock/maximized';
  import { open as openPage } from './hub/state/hub.svelte';
  import { STAGE } from './island/geometry';
  import Island from './island/Island.svelte';
  import Den from './overlay/Den.svelte';
  import Overlay from './overlay/Overlay.svelte';
  import BrowserContent from './preview/BrowserContent.svelte';
  import { insets, platforms, pressed, workArea } from './preview/desktop';
  import DesktopIcons from './preview/DesktopIcons.svelte';
  import EditorContent from './preview/EditorContent.svelte';
  import PlayerContent from './preview/PlayerContent.svelte';
  import SimWindow from './preview/SimWindow.svelte';
  import { Windows } from './preview/windows.svelte';
  import Wallpaper from './wallpaper/Wallpaper.svelte';

  const params = new URLSearchParams(location.search);
  const showWindows = params.get('windows') !== '0';
  const showIcons = params.get('icons') !== '0';
  const PINS = ['Explorer', 'Google Chrome', 'Visual Studio Code', 'Obsidian', 'Terminal', 'Spotify'];

  let width = $state(innerWidth);
  let height = $state(innerHeight);
  /** This page plays the main screen. */
  const docked = $derived(hasDock(app.settings, 0, app.env.monitors.length));
  const strip = (free: boolean) => {
    const { edge, iconSize } = app.settings.appearance.dock;
    return insets(edge, docked && free ? MARGIN + metrics(iconSize, false).thickness : 0);
  };
  /** Our own views keep clear of the dock, also while it floats above the maximized windows of other programs. */
  const area = $derived(workArea({ width, height }, strip(!app.settings.dock.autohide)));
  const maximized = $derived(workArea({ width, height }, strip(maximizedOf(app.settings.dock) === 'end')));
  const windows = new Windows(() => area, () => maximized);
  const frames = $derived(windows.frames(showWindows));

  let flyout = $state.raw<{ id: FlyoutId } | null>(null);
  let panel = $state<HTMLElement>();
  let dock = $state<HTMLElement>();
  let editing = $state(false);

  // Windows would report the free area. The views read it when they start, so it has to be set before.
  const reserve = () => {
    const [first, ...rest] = app.env.monitors;
    if (first) app.env.monitors = [{ ...first, width, height, scale: 1, workX: area.x, workY: area.y, workWidth: area.w, workHeight: area.h }, ...rest];
  };
  reserve();
  $effect(() => {
    void area;
    untrack(reserve);
  });
  $effect(() => {
    void call('apps_list').then((apps) => {
      const pinned = PINS.flatMap((name) => apps.find((a) => a.name === name) ?? []);
      if (!app.settings.dock.pinned.length) patch({ dock: { pinned } });
    });
  });

  const emit = <E extends keyof Events>(event: E, payload: Events[E]) =>
    (window as unknown as { __noble?: { emit: (event: E, payload: Events[E]) => void } }).__noble?.emit(event, payload);
  $effect(() => {
    emit('platforms', platforms(frames.toSorted((a, b) => b.z - a.z)));
  });
  /** A window dragged to the top edge has its title bar where the island is. */
  const covered = $derived(frames.some(({ rect: r }) => r.y <= area.y && Math.abs(r.x + r.w / 2 - area.x - area.w / 2) < r.w / 2 + 180));
  $effect(() => emit('island:quiet', covered));
  /** A dock that hides itself at the top edge keeps its room, see `island_offset` in windows.rs. */
  const islandTop = $derived.by(() => {
    const { edge, iconSize } = app.settings.appearance.dock;
    return area.y + (edge === 'top' && docked && app.settings.dock.autohide ? MARGIN + metrics(iconSize, false).thickness : 0);
  });

  function openHub(page: HubPage | null, tab?: string): void {
    if (page) openPage(page, { tab });
    windows.openHub();
    flyout = null;
  }
  $effect(() => windows.watch());
  $effect(() => {
    const stops = [
      on('hub:page', ({ page, tab }) => openHub(page, tab ?? undefined)),
      on('edit:mode', (value) => {
        editing = value;
        flyout = null;
      }),
      // The button that opened a panel closes it again.
      on('flyout:show', (id) => (flyout = flyout?.id === id ? null : { id })),
    ];
    return () => stops.forEach((stop) => stop());
  });

  const shortcuts: Partial<Record<HotkeyAction, () => void>> = {
    ...Object.fromEntries((['palette', 'clipboard', 'shelf', 'mixer', 'quick'] as const).map((id) => [id, () => call('flyout_toggle', { id })])),
    focus: () => void attempt(() => call('focus_toggle')),
    board: () => openHub('board'),
  };
  function keys(e: KeyboardEvent): void {
    for (const [name, run] of Object.entries(shortcuts)) {
      if (!pressed(app.settings.hotkeys[name as HotkeyAction], e)) continue;
      e.preventDefault();
      run();
    }
  }
  function outside(e: PointerEvent): void {
    const target = e.target as Node;
    if (flyout && !panel?.contains(target) && !dock?.contains(target)) flyout = null;
  }
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} onkeydown={keys} onpointerdowncapture={outside} />

<div class={['screen', { editing }]}>
  <div class="layer"><Wallpaper /></div>
  <div class="layer desk">
    {#if showIcons && !app.settings.desktop.hideIcons}<div class="shortcuts" style:left="{area.x + 14}px" style:top="{area.y + 14}px"><DesktopIcons onopen={openHub} /></div>{/if}
    <Desk />
    {#if app.settings.companion.behind}<Den />{/if}
  </div>
  <div class="layer windows">
    {#each frames as { id, title, rect, maximized, focused, z, window: w } (id)}
      <SimWindow
        {title}
        {rect}
        {maximized}
        {focused}
        {z}
        bare={!w}
        onfocus={() => windows.focus(id)}
        onmove={(x, y) => windows.move(id, x, y)}
        onmaximize={() => windows.maximize(id)}
        onminimize={w && (() => void attempt(() => call('window_minimize', { hwnd: id })))}
        onclose={() => (w ? void attempt(() => call('window_close', { hwnd: id })) : windows.closeHub())}
      >
        {#if !w}
          {#await import('./hub/Hub.svelte') then { default: Hub }}<Hub />{/await}
        {:else if w.process === 'chrome.exe'}<BrowserContent />
        {:else if w.process === 'code.exe'}<EditorContent />
        {:else if w.process === 'spotify.exe'}<PlayerContent />
        {:else}<div class="unknown"><AppIcon name={title} target={w.exe} size={72} /></div>{/if}
      </SimWindow>
    {/each}
  </div>
  <div class="layer dock-layer" bind:this={dock}>{#if docked}<Dock {openHub} />{/if}</div>
  {#if enabled('island')}
    <div class="island" style:left="{area.x + (area.w - STAGE.w) / 2}px" style:top="{islandTop}px" style:width="{STAGE.w}px" style:height="{STAGE.h}px"><Island /></div>
  {/if}
  <!-- The panel has the focus, so it lies above the island. -->
  {#if flyout}
    <div class={['flyout', flyout.id]} bind:this={panel} style:inset="{area.y}px {width - area.x - area.w}px {height - area.y - area.h}px {area.x}px">
      {#key flyout}<Flyout panel={flyout.id} onclose={() => (flyout = null)} />{/key}
    </div>
  {/if}
  <div class="layer"><Overlay /></div>
</div>

<style>
  .screen { position: fixed; inset: 0; overflow: hidden; background: #000; }
  /* Every view fills its layer like it fills its own window. Only its visible parts take the mouse. */
  .layer { position: absolute; inset: 0; isolation: isolate; pointer-events: none; }
  .desk :global(> main:not(.editing)) { pointer-events: none; }
  .desk :global(> main > *) { pointer-events: auto; }
  /* Free view of the widgets while they are arranged. */
  .editing > :is(.windows, .dock-layer) { opacity: 0; visibility: hidden; }
  .windows, .dock-layer { transition: opacity 0.2s, visibility 0.2s; }
  /* The overlay shows messages for all views. */
  .desk :global(> .messages), .windows :global(.hub > .stack), .island :global(.toasts) { display: none; }
  .island { position: absolute; isolation: isolate; pointer-events: none; }
  .shortcuts { position: absolute; pointer-events: auto; }
  .flyout { position: absolute; pointer-events: none; }
  .palette { margin-top: 14vh; }
  .unknown { display: grid; place-items: center; height: 100%; }
</style>
