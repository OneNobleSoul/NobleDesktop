<script lang="ts">
  // The visible bar: fits its icons, magnifies them under the pointer and lets pinned apps be sorted.
  import { tick, untrack } from 'svelte';
  import { app, enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Glass from '$lib/glass/Glass.svelte';
  import type { HubPage } from '$lib/types';
  import { data, savePins } from './data.svelte';
  import { move } from './groups';
  import { fitIcon, isVertical, MARGIN, metrics as metricsFor, PAD, type Metrics } from './layout';
  import { Magnifier } from './magnifier';
  import { dockMenu, type MenuEntry, type MenuRequest } from './menu';
  import Parts from './Parts.svelte';
  import { Sorter } from './sorter';

  export interface Tip { text: string; at: number }
  interface Props {
    /** Length of the resting bar. */
    length: number;
    metrics: Metrics;
    hidden: boolean;
    receiving: boolean;
    menuOpen: boolean;
    /** Something keeps an automatically hidden dock on the screen. */
    onactive: (state: { hover?: boolean; sorting?: boolean; focus?: boolean }) => void;
    ontip: (tip: Tip | null) => void;
    onmenu: (menu: MenuRequest) => void;
    openHub: (page: HubPage | null) => void;
  }
  let { length = $bindable(), metrics = $bindable(), hidden, receiving, menuOpen, onactive, ontip, onmenu, openHub }: Props = $props();

  const t = translator({ dock: ['Dock', 'Dock'] });
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const style = $derived(app.settings.appearance.dock);
  const vertical = $derived(isVertical(style.edge));

  let bar = $state<HTMLElement>();
  let size = $state({ width: 0, height: 0 });
  let screenLength = $state(0);
  let growth = $state({ before: 0, after: 0 });
  let sorting = $state(false);
  let tip: HTMLElement | null = null;
  let magnifier: Magnifier | undefined;

  // Fitting: first the media control goes, then the icons shrink.
  let count = $state({ tiles: 0, fixed: 0, media: 0 });
  const magnified = $derived(style.magnify && !calm);
  const available = $derived(screenLength - 2 * Math.max(MARGIN, metricsFor(style.iconSize, magnified).growth));
  const wantsMedia = $derived(enabled('media') && !!data.media?.available && data.media.title !== '');
  const showMedia = $derived(wantsMedia && fitIcon(style.iconSize, count.tiles, count.fixed + count.media, available) === style.iconSize);
  const m = $derived(metricsFor(fitIcon(style.iconSize, count.tiles, count.fixed + (showMedia ? count.media : 0), available), magnified));
  $effect(() => {
    metrics = m;
    length = vertical ? size.height : size.width;
  });

  const parts = () => bar?.querySelector<HTMLElement>('.parts');

  $effect(() => {
    const box = parts();
    if (!box) return;
    const own = new Magnifier(box, () => m, () => vertical, (before, after) => {
      if (Math.abs(before - growth.before) > 0.4 || Math.abs(after - growth.after) > 0.4 || before + after === 0) growth = { before, after };
      showTip();
    });
    magnifier = own;
    return () => own.destroy();
  });

  // Parts appear and disappear, so the bar is measured whenever its size changes.
  $effect(() => {
    void [size.width, size.height, m, vertical];
    untrack(measure);
  });
  function measure(): void {
    if (sorting) return;
    const along = (el: HTMLElement | null | undefined) => (el ? (vertical ? el.offsetHeight : el.offsetWidth) : 0);
    const slots = [...(bar?.querySelectorAll<HTMLElement>('[data-slot]') ?? [])];
    const media = along(bar?.querySelector<HTMLElement>('.media'));
    const icons = slots.filter((s) => s.querySelector('[data-art]'));
    const fixed = slots.reduce((n, s) => n + (icons.includes(s) ? 0 : along(s)), 0) - media;
    count = { tiles: icons.length, fixed, media: media || count.media };
    magnifier?.measure();
  }

  const fit = (): void => {
    const box = app.env.demo ? { width: innerWidth, height: innerHeight } : screen;
    screenLength = vertical ? box.height : box.width;
  };
  $effect(fit);

  const sorter = new Sorter({
    vertical: () => vertical,
    slots: () => [...(bar?.querySelectorAll<HTMLElement>('[data-sortable]') ?? [])],
    onstart: () => {
      setSorting(true);
      setTip(null);
      magnifier?.leave();
    },
    oncommit: async (from, to) => {
      savePins(move(app.settings.dock.pinned, from, to));
      setSorting(false);
      await tick();
    },
    onend: () => {
      setSorting(false);
      measure();
    },
  });
  $effect(() => () => sorter.cancel());
  function setSorting(on: boolean): void {
    sorting = on;
    onactive({ sorting: on });
  }

  /** Place of a slot along the bar, measured from the middle. */
  const place = (slot: HTMLElement): number => PAD + (magnifier?.centre(slot) ?? 0) - length / 2;
  function setTip(slot: HTMLElement | null): void {
    tip = slot;
    if (!slot) ontip(null);
  }
  function showTip(): void {
    if (tip) ontip({ text: tip.dataset.label ?? '', at: place(tip) });
  }

  function hover(e: PointerEvent): void {
    if (sorting || menuOpen) return;
    onactive({ hover: true });
    const box = parts()?.getBoundingClientRect();
    if (box && !hidden) magnifier?.move(vertical ? e.clientY - box.top : e.clientX - box.left);
    const slot = (e.target as Element).closest<HTMLElement>('[data-label]');
    if (slot === tip) return;
    setTip(slot);
    showTip();
  }
  function leave(): void {
    onactive({ hover: false });
    setTip(null);
    magnifier?.leave();
  }
  function openMenu(slot: HTMLElement, label: string, entries: MenuEntry[]): void {
    onmenu({ slot, label, entries, at: place(slot) });
    leave();
  }
  function ownMenu(e: MouseEvent): void {
    e.preventDefault();
    const box = bar?.getBoundingClientRect();
    onmenu({ slot: null, label: t('dock'), entries: dockMenu(openHub), at: box ? (vertical ? e.clientY - box.top : e.clientX - box.left) - length / 2 : 0 });
    leave();
  }

  function keys(e: KeyboardEvent): void {
    const step = e.key === (vertical ? 'ArrowDown' : 'ArrowRight') ? 1 : e.key === (vertical ? 'ArrowUp' : 'ArrowLeft') ? -1 : 0;
    if (!step || e.altKey || !bar) return;
    e.preventDefault();
    const list = [...bar.querySelectorAll<HTMLElement>('button')];
    list[(list.indexOf(document.activeElement as HTMLElement) + step + list.length) % list.length]?.focus();
  }
  function focusIn(e: FocusEvent): void {
    const slot = (e.target as Element).closest<HTMLElement>('[data-label]');
    if (!slot?.matches(':focus-visible')) return;
    onactive({ focus: true });
    setTip(slot);
    showTip();
  }
</script>

<svelte:window onresize={fit} />

<div
  class={['bar', { hidden, sorting, vertical }]}
  bind:this={bar}
  bind:offsetWidth={null, (w) => (size.width = w ?? 0)}
  bind:offsetHeight={null, (h) => (size.height = h ?? 0)}
  role="toolbar"
  aria-label={t('dock')}
  aria-orientation={vertical ? 'vertical' : 'horizontal'}
  tabindex="-1"
  data-at={style.edge}
  style:--icon="{m.icon}px"
  style:--slot="{m.slot}px"
  style:--thick="{m.thickness}px"
  style:--margin="{MARGIN}px"
  style:--pad="{PAD}px"
  style:--before="{growth.before}px"
  style:--after="{growth.after}px"
  onpointermove={hover}
  onpointerleave={leave}
  onkeydown={keys}
  onfocusin={focusIn}
  onfocusout={() => {
    onactive({ focus: false });
    setTip(null);
  }}
  oncontextmenu={ownMenu}
>
  <Glass class="dock-ground" radius={Math.min(app.settings.appearance.surface.radius, m.thickness * 0.36)}>
    <Parts icon={m.icon} {vertical} {receiving} {showMedia} {sorter} {openHub} {openMenu} />
  </Glass>
</div>

<style>
  .bar { position: absolute; width: max-content; height: max-content; outline: none; pointer-events: auto; transition: transform 0.28s var(--ease); }
  /* The ground grows with the icons. Equal negative margins keep the measured size of the bar at rest. */
  .bar :global(.dock-ground) { overflow: visible; margin: 0 calc(-1 * var(--after)) 0 calc(-1 * var(--before)); padding: 0 calc(var(--pad) + var(--after)) 0 calc(var(--pad) + var(--before)); }
  .vertical :global(.dock-ground) { margin: calc(-1 * var(--before)) 0 calc(-1 * var(--after)); padding: calc(var(--pad) + var(--before)) 0 calc(var(--pad) + var(--after)); }
  .sorting :global([data-sortable]:not([data-dragging])) { transition: translate 0.2s var(--ease); }

  [data-at='bottom'], [data-at='top'] { left: 50%; translate: -50%; --along: var(--slot); --across: var(--thick); --pill-w: 16px; --pill-h: 4px; --dots-w: 10px; --dots-h: 4px; }
  [data-at='left'], [data-at='right'] { top: 50%; translate: 0 -50%; --along: var(--thick); --across: var(--slot); --pill-w: 4px; --pill-h: 16px; --dots-w: 4px; --dots-h: 10px; }
  [data-at='bottom'] { bottom: var(--margin); --origin: 50% 100%; --dots: auto 0 3px; --reach-out: 0 0 calc(-1 * var(--margin)); --hop: translateY(-26%); --away: translateY(calc(100% + 2 * var(--margin))); }
  [data-at='top'] { top: var(--margin); --origin: 50% 0; --dots: 3px 0 auto; --reach-out: calc(-1 * var(--margin)) 0 0; --hop: translateY(26%); --away: translateY(calc(-100% - 2 * var(--margin))); }
  [data-at='left'] { left: var(--margin); --origin: 0 50%; --dots: 0 auto 0 3px; --reach-out: 0 0 0 calc(-1 * var(--margin)); --hop: translateX(26%); --away: translateX(calc(-100% - 2 * var(--margin))); }
  [data-at='right'] { right: var(--margin); --origin: 100% 50%; --dots: 0 3px 0 auto; --reach-out: 0 calc(-1 * var(--margin)) 0 0; --hop: translateX(-26%); --away: translateX(calc(100% + 2 * var(--margin))); }
  .hidden { transform: var(--away); }
</style>
