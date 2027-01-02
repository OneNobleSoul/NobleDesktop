<script lang="ts">
  // The dock window: only the bar, its tooltip and its menu. Everything else is transparent and lets
  // clicks through. The preview page uses the same component full screen.
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { watchWorkArea } from '$lib/state/env.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { onFileDrop } from '$lib/tools/fileDrop';
  import type { HubPage } from '$lib/types';
  import Bar, { type Tip } from './Bar.svelte';
  import { watchDock } from './data.svelte';
  import DockMenu from './DockMenu.svelte';
  import { clampCentre, hasNeighbour, hitRegions, INNER_SENSOR, isVertical, MARGIN, metrics, SENSOR, windowSize, type DockMode } from './layout';
  import type { MenuRequest } from './menu';

  interface Props { openHub?: (page: HubPage | null) => void }
  let { openHub = (page) => void attempt(() => call('open_hub', { page })) }: Props = $props();

  const t = translator({ menu: ['Menü', 'Menu'] });
  const index = Number(new URLSearchParams(location.search).get('monitor')) || 0;
  const edge = $derived(app.settings.appearance.dock.edge);
  const vertical = $derived(isVertical(edge));

  let area = $state({ width: innerWidth, height: innerHeight });
  const monitor = $derived(app.env.monitors[index]);
  /** Size of the monitor. `screen` still describes the old one for a moment after the window was moved. */
  const room = $derived.by(() => {
    if (app.env.demo) return area;
    return monitor ? { width: monitor.width / monitor.scale, height: monitor.height / monitor.scale } : { width: screen.width, height: screen.height };
  });
  const sensor = $derived(monitor && hasNeighbour(edge, monitor, app.env.monitors) ? INNER_SENSOR : SENSOR);
  let length = $state(0);
  let m = $state.raw(metrics(44, false));
  let active = $state({ hover: false, sorting: false, focus: false });
  let receiving = $state(false);
  let menu = $state.raw<MenuRequest | null>(null);
  let menuSize = $state({ width: 0, height: 0 });
  let tip = $state.raw<Tip | null>(null);
  let tipSize = $state({ width: 0, height: 0 });

  const awake = $derived(active.hover || active.sorting || active.focus || receiving || menu !== null);
  let hidden = $state(app.settings.dock.autohide);
  const mode: DockMode = $derived(menu ? 'menu' : hidden ? 'hidden' : active.hover || active.sorting || receiving ? 'hover' : 'rest');

  $effect(watchDock);
  watchWorkArea();
  $effect(() =>
    onFileDrop({
      hover: (over) => (receiving = over && enabled('shelf')),
      drop: (paths) => void (enabled('shelf') && attempt(() => call('shelf_add', { paths }))),
    }),
  );
  $effect(() => {
    if (!app.settings.dock.autohide) {
      hidden = false;
      return;
    }
    // A short stay at the edge is needed, so passing by does not open the dock.
    const timer = setTimeout(() => (hidden = !awake), awake ? 90 : 450);
    return () => clearTimeout(timer);
  });

  // The window has room for magnified icons and tooltips and grows further for an open menu.
  const along = (box: { width: number; height: number }) => (vertical ? box.height : box.width);
  const away = (box: { width: number; height: number }) => (vertical ? box.width : box.height);
  const wanted = $derived(
    windowSize(
      edge,
      m,
      {
        bar: length,
        tooltip: vertical ? { main: 0, cross: 220 } : { main: 260, cross: 46 },
        menu: menu && menuSize.width ? { main: along(menuSize), cross: away(menuSize) } : null,
      },
      room,
    ),
  );
  const size = $derived(`${wanted.width}x${wanted.height}`);
  $effect(() => {
    if (!length) return;
    const [width, height] = size.split('x').map(Number) as [number, number];
    void attempt(() => call('dock_resize', { width, height }));
  });
  $effect(() => {
    if (length) void attempt(() => call('set_hit_regions', { regions: hitRegions(edge, area, m, length, mode, sensor) }));
  });

  // Places are measured from the middle, because the window grows around it.
  const tipAt = $derived(tip ? clampCentre(along(area) / 2 + tip.at, along(tipSize), along(area)) : 0);
  const menuAt = $derived(menu ? clampCentre(along(area) / 2 + menu.at, along(menuSize), along(area), 12) : 0);
  // Shown once the window is large enough, so the menu never appears cut off.
  const menuFits = $derived(menuSize.width > 0 && along(area) >= along(menuSize) && away(area) >= away(menuSize) + MARGIN + m.thickness + 8);

  function openMenu(request: MenuRequest): void {
    menuSize = { width: 0, height: 0 };
    tip = null;
    menu = request;
  }
  function closeMenu(refocus: boolean): void {
    const slot = menu?.slot;
    menu = null;
    if (refocus) slot?.focus();
  }
</script>

<svelte:window onblur={() => closeMenu(false)} onpointerdown={() => (tip = null)} />

<div class="dock" data-edge={edge} bind:clientWidth={null, (w) => (area.width = w ?? 0)} bind:clientHeight={null, (h) => (area.height = h ?? 0)}>
  {#if hidden}
    <div
      class="sensor"
      role="presentation"
      style:--length="{length}px"
      style:--sensor="{sensor}px"
      onpointerenter={() => (active.hover = true)}
      onpointerleave={() => (active.hover = false)}
    ></div>
  {/if}
  {#if menu}
    <button
      type="button"
      class="outside"
      tabindex="-1"
      aria-hidden="true"
      onclick={() => closeMenu(true)}
      oncontextmenu={(e) => {
        e.preventDefault();
        closeMenu(false);
      }}
    ></button>
  {/if}

  <Bar {index} {room} bind:length bind:metrics={m} {hidden} {receiving} menuOpen={menu !== null} onactive={(state) => Object.assign(active, state)} ontip={(next) => (tip = next)} onmenu={openMenu} {openHub} />

  {#if tip && !menu && !hidden}
    <div
      class="tip"
      role="tooltip"
      style:--at="{tipAt}px"
      style:--off="{MARGIN + m.thickness + m.rise}px"
      bind:offsetWidth={null, (w) => (tipSize.width = w ?? 0)}
      bind:offsetHeight={null, (h) => (tipSize.height = h ?? 0)}
    >
      {tip.text}
    </div>
  {/if}
  {#if menu}
    <div
      class={['pop', { ready: menuFits }]}
      style:--at="{menuAt}px"
      style:--off="{MARGIN + m.thickness + 8}px"
      bind:offsetWidth={null, (w) => (menuSize.width = w ?? 0)}
      bind:offsetHeight={null, (h) => (menuSize.height = h ?? 0)}
    >
      <DockMenu entries={menu.entries} label={`${t('menu')}: ${menu.label}`} onclose={closeMenu} />
    </div>
  {/if}
</div>

<style>
  .dock { position: absolute; inset: 0; overflow: hidden; pointer-events: none; }
  .sensor, .outside, .pop { position: absolute; pointer-events: auto; }
  .outside { inset: 0; border: 0; background: transparent; }

  .tip {
    position: absolute; width: max-content; max-width: 210px; padding: 5px 11px; border-radius: min(var(--radius), 9px); background: var(--surface); color: var(--text);
    font-size: 13px; font-weight: 600; line-height: 1.35; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; box-shadow: 0 0 0 1px var(--line), 0 4px 14px rgb(0 0 0 / 0.28);
    animation: appear 0.12s var(--ease);
  }
  .pop { opacity: 0; }
  .ready { opacity: 1; animation: appear 0.14s var(--ease); }
  @keyframes appear { from { opacity: 0; } }

  [data-edge='bottom'] > :is(.tip, .pop) { bottom: var(--off); left: var(--at); }
  [data-edge='top'] > :is(.tip, .pop) { top: var(--off); left: var(--at); }
  [data-edge='left'] > :is(.tip, .pop) { left: var(--off); top: var(--at); }
  [data-edge='right'] > :is(.tip, .pop) { right: var(--off); top: var(--at); }
  .sensor { left: calc(50% - var(--length) / 2); width: var(--length); height: var(--sensor); }
  [data-edge='bottom'] > .sensor { bottom: 0; }
  [data-edge='top'] > .sensor { top: 0; }
  [data-edge='left'] > .sensor, [data-edge='right'] > .sensor { top: calc(50% - var(--length) / 2); left: 0; width: var(--sensor); height: var(--length); }
  [data-edge='right'] > .sensor { left: auto; right: 0; }
</style>
