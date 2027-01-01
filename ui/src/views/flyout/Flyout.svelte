<script lang="ts">
  // One window for clipboard, shelf, mixer, palette, quick settings, text from the screen and the desktop icons. While it is hidden nothing is mounted.
  // The preview page uses the same component above its simulated desktop.
  import { untrack, type Component } from 'svelte';
  import Toaster from '$lib/components/Toaster.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Glass from '$lib/glass/Glass.svelte';
  import { call, on } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { watchWorkArea } from '$lib/state/env.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { FlyoutId } from '$lib/types';
  import type { PanelProps } from './panel';

  interface Props { panel?: FlyoutId; onclose?: () => void }
  let { panel, onclose }: Props = $props();

  const t = translator({
    clipboard: ['Zwischenablage', 'Clipboard'],
    shelf: ['Ablage', 'Shelf'],
    mixer: ['Lautstärke', 'Volume'],
    palette: ['Suchen und starten', 'Search and launch'],
    quick: ['Schnelleinstellungen', 'Quick settings'],
    text: ['Text vom Bildschirm', 'Text from the screen'],
    desktop: ['Desktop', 'Desktop'],
    failed: ['Dieser Bereich lässt sich gerade nicht laden.', 'This panel cannot be loaded right now.'],
  });
  const panels: Record<FlyoutId, () => Promise<{ default: Component<PanelProps> }>> = {
    clipboard: () => import('./clipboard/ClipboardPanel.svelte'),
    shelf: () => import('./shelf/ShelfPanel.svelte'),
    mixer: () => import('./mixer/MixerPanel.svelte'),
    palette: () => import('./palette/PalettePanel.svelte'),
    quick: () => import('./quick/QuickPanel.svelte'),
    text: () => import('./text/TextPanel.svelte'),
    desktop: () => import('./desktop/DesktopPanel.svelte'),
  };
  const isPanel = (id: string | null): id is FlyoutId => id !== null && Object.hasOwn(panels, id);

  const wanted = new URLSearchParams(location.search).get('panel');
  let open = $state.raw<{ id: FlyoutId } | null>(untrack(() => (panel ? { id: panel } : !onclose && isPanel(wanted) ? { id: wanted } : null)));
  /** Keeps the shelf open while files are collected from other windows. */
  let pinned = $state(false);
  let box = $state<HTMLElement>();
  let size = $state({ width: 0, height: 0 });
  let area = $state({ width: 0, height: 0 });

  const edge = $derived(open?.id === 'palette' ? 'middle' : app.settings.appearance.dock.edge);

  function hide(): void {
    if (!open) return;
    open = null;
    pinned = false;
    if (onclose) onclose();
    else void attempt(() => call('flyout_hide'));
  }

  watchWorkArea();
  // The window waits in the background, so a hotkey should not have to load anything first.
  $effect(() => {
    if (!onclose) for (const load of Object.values(panels)) load().catch(() => {});
  });
  $effect(() =>
    on('flyout:show', (id) => {
      // A new object mounts the panel again, so it starts fresh every time.
      open = { id };
      pinned = false;
    }),
  );
  $effect(() => {
    // Another edge moves the box without changing its size.
    void edge;
    if (onclose || !box || !size.width || !area.width) return;
    // The offsets are the final place. The box is still sliding in at this moment.
    const { offsetLeft: x, offsetTop: y } = box;
    void attempt(() => call('set_hit_regions', { regions: [{ x, y, w: size.width, h: size.height }] }));
  });
</script>

<svelte:window
  onblur={() => !pinned && !app.env.demo && hide()}
  onkeydown={(e) => {
    if (e.key !== 'Escape' || e.defaultPrevented) return;
    e.preventDefault();
    hide();
  }}
/>

<div class={['flyout', edge]} bind:clientWidth={null, (w) => (area.width = w ?? 0)} bind:clientHeight={null, (h) => (area.height = h ?? 0)}>
  {#if open}
    {#key open}
      {#await panels[open.id]() then { default: Panel }}
        <div
          class={['box', open.id]}
          bind:this={box}
          bind:offsetWidth={null, (w) => (size.width = w ?? 0)}
          bind:offsetHeight={null, (h) => (size.height = h ?? 0)}
          role="dialog"
          aria-label={t(open.id)}
        >
          <Glass class="panel" radius={Math.min(app.settings.appearance.surface.radius, 22)}>
            <Panel {hide} {pinned} setPinned={(on) => (pinned = on)} />
          </Glass>
        </div>
      {:catch}
        <p class="failed" role="alert">{t('failed')}</p>
      {/await}
    {/key}
  {/if}
  {#if !onclose}<Toaster />{/if}
</div>

<style>
  .flyout { position: absolute; inset: 0; display: flex; padding: 16px; overflow: hidden; pointer-events: none; }
  .bottom { align-items: end; justify-content: center; }
  .top { align-items: start; justify-content: center; }
  .left { align-items: center; justify-content: start; }
  .right { align-items: center; justify-content: end; }
  .middle { align-items: start; justify-content: center; }
  .box { --from: 0 10px; display: flex; max-width: 100%; max-height: 100%; pointer-events: auto; animation: rise 0.2s var(--ease); }
  .top .box, .middle .box { --from: 0 -10px; }
  .left .box { --from: -10px 0; }
  .right .box { --from: 10px 0; }
  .clipboard { width: 440px; height: 580px; }
  .shelf { width: 440px; height: 440px; }
  .mixer { width: 400px; }
  .palette { width: 660px; }
  .text { width: 560px; height: 460px; }
  .desktop { width: 660px; height: 560px; }
  .box > :global(.panel) { display: flex; flex-direction: column; width: 100%; min-height: 0; }
  /* Lists need a calmer ground than widgets. Opaque materials have an opacity of 1 and stay as they are. */
  .box > :global(.panel)::before {
    content: ''; position: absolute; inset: 0; z-index: -1;
    background: rgb(var(--glass-base, var(--surface-rgb)) / calc((1 - var(--glass-opacity, 1)) * 0.7));
  }
  /* A panel opens on request, so its glass has to be there at once. */
  .box > :global(.panel > .picture) { animation-duration: 0.15s; }
  .failed { align-self: center; padding: 14px 18px; border-radius: 12px; background: var(--surface); }
  @keyframes rise { from { opacity: 0; translate: var(--from); } }
</style>
