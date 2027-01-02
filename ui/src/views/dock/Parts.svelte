<script lang="ts">
  // What lies on the bar and what it does. Sizes and movement belong to Bar.svelte.
  import { tick } from 'svelte';
  import ClipboardList from '@lucide/svelte/icons/clipboard-list';
  import Inbox from '@lucide/svelte/icons/inbox';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import MessageCircle from '@lucide/svelte/icons/message-circle';
  import Plus from '@lucide/svelte/icons/plus';
  import Search from '@lucide/svelte/icons/search';
  import SlidersVertical from '@lucide/svelte/icons/sliders-vertical';
  import ToggleRight from '@lucide/svelte/icons/toggle-right';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import { windowsFor } from '$lib/tools/screens';
  import type { FlyoutId, HubPage, StartApp } from '$lib/types';
  import Clock from './Clock.svelte';
  import { data, savePins } from './data.svelte';
  import FocusRing from './FocusRing.svelte';
  import { buildApps, clickAction, move, type DockApp } from './groups';
  import MediaMini from './MediaMini.svelte';
  import { appMenu, focusMenu, messagesMenu, type MenuEntry } from './menu';
  import Slot from './Slot.svelte';
  import type { Sorter } from './sorter';

  interface Props {
    /** Monitor of this dock. */
    index: number;
    icon: number;
    vertical: boolean;
    /** Files hover above the dock and will land on the shelf. */
    receiving: boolean;
    showMedia: boolean;
    sorter: Sorter;
    openHub: (page: HubPage | null) => void;
    openMenu: (slot: HTMLElement, label: string, entries: MenuEntry[]) => void;
  }
  let { index, icon, vertical, receiving, showMedia, sorter, openHub, openMenu }: Props = $props();

  const t = translator({
    search: ['Suchen und starten', 'Search and launch'],
    clipboard: ['Zwischenablage', 'Clipboard'],
    shelf: ['Ablage', 'Shelf'],
    drop: ['Auf die Ablage legen', 'Put on the shelf'],
    mixer: ['Lautstärke', 'Volume'],
    quick: ['Schnelleinstellungen', 'Quick settings'],
    desktop: ['Desktop', 'Desktop'],
    messages: ['Nachrichten', 'Messages'],
    empty: ['Apps anheften', 'Pin apps'],
    focus: ['Fokus', 'Focus'],
    rest: ['Pause', 'Break'],
  });

  const order: string[] = [];
  const pinned = $derived(app.settings.dock.pinned);
  const apps = $derived(buildApps(windowsFor(data.windows, index, app.settings, app.env.monitors.length), pinned, data.startMenu, app.settings.dock.showRunning, order));
  const split = $derived(pinned.length);
  const services = $derived(enabled('messages') ? app.settings.messages.filter((m) => m.enabled) : []);
  const unread = $derived(data.unread.reduce((n, u) => n + u.count, 0));
  const focus = $derived(enabled('focus') && data.focus && data.focus.phase !== 'idle' ? data.focus : null);
  let launching = $state<string | null>(null);

  const flyout = (id: FlyoutId) => void attempt(() => call('flyout_toggle', { id }));

  function launch(entry: DockApp): void {
    launching = entry.key;
    void attempt(() => call('app_launch', { target: entry.target }));
  }
  function click(entry: DockApp): void {
    if (sorter.dragged) {
      sorter.dragged = false;
      return;
    }
    const action = clickAction(entry, data.focused);
    if (action.do === 'launch') launch(entry);
    else void attempt(() => call(action.do === 'activate' ? 'window_activate' : 'window_minimize', { hwnd: action.hwnd }));
  }
  /** Alt and an arrow key move a pinned app, like dragging it. */
  async function sortByKey(e: KeyboardEvent): Promise<void> {
    const slot = document.activeElement as HTMLElement | null;
    const from = pinned.findIndex((p) => p.id === slot?.dataset.sortable);
    const step = e.key === (vertical ? 'ArrowDown' : 'ArrowRight') ? 1 : e.key === (vertical ? 'ArrowUp' : 'ArrowLeft') ? -1 : 0;
    if (!e.altKey || !step || from < 0) return;
    e.preventDefault();
    e.stopPropagation();
    savePins(move(pinned, from, Math.max(0, from + step)));
    await tick();
    slot?.focus();
  }
  const messages = (slot: HTMLElement) => openMenu(slot, t('messages'), messagesMenu(services, data.unread));
  const startMenu = (): StartApp[] => data.startMenu;
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={['parts', { vertical }]} onkeydown={(e) => void sortByKey(e)} style:--icon="{icon}px">
  <Slot label="NobleDesktop" onclick={() => openHub(null)}>
    <svg class="mark" viewBox="0 0 20 20" aria-hidden="true"><path d="M3 16V4l14 12V4" /></svg>
  </Slot>
  <Slot label={t('search')} onclick={() => flyout('palette')}><span class="glyph"><Search /></span></Slot>
  <span class="line" data-slot></span>

  {#each apps as entry, i (entry.key)}
    {#if i === split && split > 0}<span class="line" data-slot></span>{/if}
    <Slot
      label={entry.name}
      windows={entry.windows.length > 1 ? 2 : entry.windows.length ? 1 : 0}
      focused={entry.windows.some((w) => w.hwnd === data.focused)}
      sortable={entry.pinned?.id}
      onclick={() => click(entry)}
      onmiddle={() => launch(entry)}
      onmenu={(slot) => openMenu(slot, entry.name, appMenu(entry, startMenu()))}
      onpress={entry.pinned ? (e, slot) => sorter.press(e, slot) : undefined}
    >
      <span class={['app', { launching: launching === entry.key, asleep: entry.windows.length > 0 && entry.windows.every((w) => w.minimized) }]} onanimationend={() => (launching = null)}>
        <AppIcon name={entry.name} target={entry.target} size={icon} />
      </span>
    </Slot>
  {:else}
    <Slot label={t('empty')} onclick={() => openHub('dock')}><span class="empty"><Plus /></span></Slot>
  {/each}

  <span class="line" data-slot></span>
  {#if showMedia && data.media}
    <span data-slot><MediaMini media={data.media} {vertical} /></span>
  {/if}
  {#if focus}
    <Slot label={focus.label || t(focus.phase === 'work' ? 'focus' : 'rest')} onclick={() => void attempt(() => call('focus_toggle'))} onmenu={(slot) => openMenu(slot, t('focus'), focusMenu(focus))}>
      <FocusRing {focus} />
    </Slot>
  {/if}
  {#if services.length}
    <Slot label={t('messages')} badge={unread} onclick={() => { const slot = document.activeElement; if (slot instanceof HTMLElement) messages(slot); }} onmenu={messages}>
      <span class="glyph"><MessageCircle /></span>
    </Slot>
  {/if}
  {#if app.settings.desktop.hideIcons}<Slot label={t('desktop')} onclick={() => flyout('desktop')}><span class="glyph"><LayoutGrid /></span></Slot>{/if}
  {#if enabled('shelf')}
    <Slot label={t(receiving ? 'drop' : 'shelf')} onclick={() => flyout('shelf')}><span class={['glyph', { receiving }]}><Inbox /></span></Slot>
  {/if}
  {#if enabled('clipboard')}<Slot label={t('clipboard')} onclick={() => flyout('clipboard')}><span class="glyph"><ClipboardList /></span></Slot>{/if}
  {#if enabled('mixer')}<Slot label={t('mixer')} onclick={() => flyout('mixer')}><span class="glyph"><SlidersVertical /></span></Slot>{/if}
  {#if enabled('quick')}<Slot label={t('quick')} onclick={() => flyout('quick')}><span class="glyph"><ToggleRight /></span></Slot>{/if}
  {#if app.settings.appearance.dock.showClock}<Clock {vertical} label={t('quick')} onclick={enabled('quick') ? () => flyout('quick') : undefined} />{/if}
</div>

<style>
  .parts { position: relative; z-index: 2; display: flex; align-items: center; }
  .vertical { flex-direction: column; }
  .line { flex: none; width: 13px; height: calc(var(--icon) * 0.62); background: linear-gradient(currentColor, currentColor) center / 1px 100% no-repeat; opacity: 0.22; }
  .vertical .line { width: calc(var(--icon) * 0.62); height: 13px; background-size: 100% 1px; }
  .glyph { display: grid; place-items: center; width: 100%; height: 100%; border-radius: calc(var(--icon) * 0.26); transition: background 0.15s; }
  .glyph :global(svg) { width: 55%; height: 55%; stroke-width: 1.8; }
  .mark { width: 50%; height: 50%; fill: none; stroke: var(--accent); stroke-width: 3.4; stroke-linecap: round; stroke-linejoin: round; }
  .receiving { background: var(--accent); color: var(--on-accent); }
  .empty { display: grid; place-items: center; width: 88%; height: 88%; border: 1.5px dashed currentColor; border-radius: calc(var(--icon) * 0.26); opacity: 0.6; }
  .empty :global(svg) { width: 45%; height: 45%; }
  .app { display: block; transition: opacity 0.2s; }
  .asleep { opacity: 0.62; }
  .launching { animation: hop 0.62s 2 var(--ease); }
  @keyframes hop {
    0%, 100% { transform: none; }
    45% { transform: var(--hop); }
  }
</style>
