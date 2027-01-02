<script lang="ts">
  // The view on another screen while a game runs. Nothing in it moves by itself, so it costs the game
  // nothing, and nothing takes the focus away from it.
  import X from '@lucide/svelte/icons/x';
  import { attempt } from '$lib/components/toast.svelte';
  import Toaster from '$lib/components/Toaster.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { BesideTile, ModuleId, WidgetInstance } from '$lib/types';
  import { setQuiet } from '$lib/widgets/context';
  import WidgetFrame from '$lib/widgets/WidgetFrame.svelte';
  import { layout, type Spot } from './layout';

  const t = translator({
    title: ['Ansicht neben dem Spiel', 'View beside the game'],
    close: ['Schließen', 'Close'],
  });

  /**
   * The widget of each tile. With `zoom` it is drawn larger than the others, to be read from a distance.
   * Lyrics stay off, because they would ask a server for every song.
   */
  const WIDGETS: Record<BesideTile, { kind: string; module?: ModuleId; zoom?: number; config: Record<string, unknown> }> = {
    clock: { kind: 'clock', config: { style: 'large', date: true, seconds: false, surface: false } },
    music: { kind: 'media', module: 'media', zoom: 1.25, config: { backdrop: false, lyrics: false } },
    mixer: { kind: 'mixer', module: 'mixer', zoom: 1.2, config: { sessions: true } },
    messages: { kind: 'messages', module: 'messages', zoom: 1.2, config: {} },
    playtime: { kind: 'playtime', module: 'games', config: {} },
  };

  setQuiet();
  const monitor = Number(new URLSearchParams(location.search).get('monitor')) || 0;
  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);

  const tiles = $derived.by((): BesideTile[] => {
    const list = app.settings.games.beside.tiles.filter((tile) => {
      const { module } = WIDGETS[tile];
      return !module || enabled(module);
    });
    return list.length ? list : ['clock'];
  });
  const plan = $derived(layout(tiles, { w: width, h: height }));
  const radius = $derived(Math.round(app.settings.appearance.surface.radius * Math.max(1, plan.zoom)));

  const widget = ({ tile, x, y, w, h }: Spot): WidgetInstance => {
    const { kind, config } = WIDGETS[tile];
    return { id: `beside-${tile}`, kind, monitor, x, y, w, h, config };
  };
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} oncontextmenu={(e) => e.preventDefault()} />

<main class="beside" aria-label={t('title')}>
  {#each plan.spots as spot (spot.tile)}
    <div class="tile" style:left="{spot.x}px" style:top="{spot.y}px">
      <WidgetFrame widget={widget(spot)} zoom={plan.zoom * (WIDGETS[spot.tile].zoom ?? 1)} {radius} material="flat" backdrop="none" interactive onconfig={() => {}} />
    </div>
  {/each}
  <button type="button" class="close" style:zoom={plan.zoom} style:right="{plan.side / plan.zoom}px" onclick={() => attempt(() => call('beside_show', { on: false }))}><X aria-hidden="true" />{t('close')}</button>
</main>
<Toaster />

<style>
  .beside { position: fixed; inset: 0; overflow: hidden; background: radial-gradient(85% 110% at 10% 0%, rgb(var(--accent-rgb) / 0.09), transparent 75%) var(--bg); color: var(--text); }
  .beside :global(*) { transition: none !important; animation: none !important; }
  /* There is no picture behind the clock that it has to stand out from. */
  .tile :global(.bare) { text-shadow: none; }
  .tile { position: absolute; }
  .close { position: absolute; top: 8px; display: flex; align-items: center; gap: 6px; height: 30px; padding: 0 12px 0 9px; border: 0; border-radius: 15px; background: none; color: var(--muted); font-weight: 600; font-size: 13px; }
  .close:hover { background: var(--hover); color: var(--text); }
  .close :global(svg) { width: 15px; height: 15px; }
</style>
