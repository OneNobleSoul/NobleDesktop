<script lang="ts">
  // The bar at the top edge of the main monitor. Its window is larger than what is to be seen and
  // lets the mouse through everywhere outside of the regions it reports.
  import { cubicOut } from 'svelte/easing';
  import { fade, fly, type TransitionConfig } from 'svelte/transition';
  import Toaster from '$lib/components/Toaster.svelte';
  import { attempt, toasts } from '$lib/components/toast.svelte';
  import { call, isTauri, on } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { watchWorkArea } from '$lib/state/env.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import { hasDock } from '$lib/tools/screens';
  import type { CallState } from '$lib/types';
  import { join } from '$lib/widgets/data/join';
  import { useSeconds } from '$lib/widgets/data/now.svelte';
  import { useAudio, useFocus } from '$lib/widgets/data/sources';
  import Capsule from './Capsule.svelte';
  import { below, EDGE, frame as frameFor, HANDLE, LOW_SCREEN, onButton, PANEL, reaches, regions, type Point, type Shape } from './geometry';
  import Line from './Line.svelte';
  import { watchNews } from './news.svelte';
  import { Notes } from './notes.svelte';
  import { Opener } from './opener.svelte';
  import Panel from './Panel.svelte';
  import { useSong } from '$lib/media/player.svelte';
  import { lastTab, pick, remember, tabsFor, type Tab } from './tabs';
  import { topicOf } from './topic';
  import { useCountdown } from './useCountdown.svelte';

  const t = translator({ open: ['Insel öffnen', 'Open the island'] });
  watchWorkArea();

  let root: HTMLElement;
  let width = $state(0);
  let capsule = $state(0);
  /** Width of the button in the closed island. */
  let button = $state(0);
  /** The pointer is on it, and opening the panel would take it away. */
  let aiming = $state(false);
  let discreet = $state(false);
  let covered = $state(false);
  let paused = $state(false);
  let talk = $state.raw<CallState>({ active: false, name: '', exe: '', since: 0, muted: false });
  let chosen = $state<string>(lastTab());

  const options = $derived(app.settings.island);
  const quiet = $derived(covered && options.quietWhenCovered);
  const flat = $derived.by(() => {
    const main = app.env.monitors[0];
    return main !== undefined && main.height / main.scale < LOW_SCREEN;
  });
  const frame = $derived(frameFor(flat));
  /** A dock that hides itself at the top edge needs that edge. */
  const floating = $derived(hasDock(app.settings, 0, app.env.monitors.length) && app.settings.dock.autohide && app.settings.appearance.dock.edge === 'top');

  const notes = new Notes();
  watchNews(notes);
  const opener = new Opener({
    hover: () => options.hover,
    quiet: () => quiet,
    blocked: () => topic?.kind === 'note' || (aiming && button > 0),
    held: () => document.hasFocus() && root.querySelector('.panel :focus-visible') !== null,
  });
  $effect(() => () => opener.stop());

  const tabs = $derived(tabsFor(enabled, talk.active));
  const tab = $derived(pick(tabs, chosen));
  const focus = useFocus(() => enabled('focus'));
  const audio = useAudio(() => opener.open && tab === 'sound');
  const song = useSong(() => (opener.open ? tab === 'music' : topic?.kind === 'music'));
  const countdown = useCountdown();
  const topic = $derived(topicOf({ call: talk, note: notes.current, event: countdown.event, discreet, focus: enabled('focus') ? focus.value : undefined, media: enabled('media') ? song.media : undefined }));
  const second = useSeconds(() => (opener.open ? tab === 'call' : topic?.kind === 'call' || topic?.kind === 'focus'));

  /** Above a maximized window there is only a line, until the pointer wants to know what is new. */
  const small = $derived(quiet && !(topic?.kind === 'note' && opener.over));
  const shape = $derived<Shape>({
    open: opener.open,
    capsule: topic && !small ? capsule : 0,
    hover: options.hover,
    floating,
    flat,
    toasts: toasts.filter((toast) => toast.action).length,
  });
  const progress = $derived.by(() => {
    if (topic?.kind === 'focus' && focus.value.totalMs) return Math.max(0, focus.value.endsAt - second.ms) / focus.value.totalMs;
    if (topic?.kind === 'event') return countdown.left;
    return topic?.kind === 'music' && song.media.durationMs ? song.position / song.media.durationMs : undefined;
  });

  const TEXT_FIELD = 'input:not([type="range"])';
  const isTyping = () => root.querySelector(`.panel ${TEXT_FIELD}:focus`) !== null;
  $effect(() => live('call', () => call('call_state'), (state) => {
    if (state.active && !talk.active && !isTyping()) chosen = 'call';
    else if (!state.active && chosen === 'call') chosen = lastTab();
    talk = state;
  }));
  $effect(() => live('discreet', () => call('discreet_state'), ({ status }) => (discreet = status === 'on' || status === 'partly')));
  $effect(() => {
    const stops = [on('island:quiet', (value) => (covered = value)), on('visuals:paused', (value) => (paused = value))];
    return () => stops.forEach((stop) => stop());
  });
  $effect(() => {
    if (opener.over && topic?.kind === 'note') notes.hold();
  });

  let sent = '';
  $effect(() => {
    if (!width) return;
    const areas = regions(width, shape);
    const key = JSON.stringify(areas);
    if (key === sent) return;
    sent = key;
    void attempt(() => call('set_hit_regions', { regions: areas }));
  });

  // The window only gets the mouse on its regions, so on Windows the backend follows the pointer.
  // It says nothing while a button is held: dragging something past here neither opens nor closes.
  const AWAY: Point = { x: -1, y: -1 };
  function point(p: Point): void {
    aiming = onButton(width, shape, button, p);
    opener.pointer(reaches(width, shape, p));
  }
  $effect(() => (isTauri ? on('pointer', point) : undefined));
  function move(e: PointerEvent): void {
    if (isTauri || e.buttons) return;
    const { x, y } = root.getBoundingClientRect();
    // On the page of the whole desktop a panel of the dock can lie above the island.
    point((e.target as Element).closest?.('.flyout') ? AWAY : { x: e.clientX - x, y: e.clientY - y });
  }

  function choose(next: Tab): void {
    chosen = next;
    if (next !== 'call') remember(next);
  }
  function press(e: MouseEvent): void {
    if (topic?.kind === 'note' && !small) {
      topic.note.run?.();
      notes.next();
      // What has just opened may lie below the panel.
      opener.rest();
      return;
    }
    opener.show();
    // Opened with the keyboard, so it goes on there.
    if (e.detail === 0) requestAnimationFrame(() => root.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')?.focus());
  }
  function enter(id: string): void {
    void join(id);
    // The browser comes to the front, below the panel.
    opener.rest();
  }
  function settings(): void {
    void attempt(() => call('open_hub', { page: 'settings', tab: 'island' }));
    opener.hide();
  }
  function key(e: KeyboardEvent): void {
    if (e.key === 'Escape' && opener.open) opener.hide();
  }
  /** Clicks do not give the keyboard to this window. */
  function type(e: PointerEvent): void {
    if ((e.target as Element).closest(TEXT_FIELD)) void attempt(() => call('focus_window'));
  }

  const isStill = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  /** The panel grows out of the closed island and goes back into it. */
  function unfold(_: Element, { duration }: { duration: number }): TransitionConfig {
    const side = (PANEL.w - (capsule || HANDLE.w)) / 2;
    // More than the panel itself, because its shadow lies outside.
    const inset = (hidden: number, t: number, u: number) => `${(hidden * u - 48 * t).toFixed(1)}px`;
    return {
      duration: isStill() ? 0 : duration,
      easing: cubicOut,
      css: (t, u) => `clip-path: inset(${inset(0, t, u)} ${inset(side, t, u)} ${inset(PANEL.h - frame.h, t, u)} round ${frame.h / 2}px); opacity: ${Math.min(1, t * 4)}`,
    };
  }
  const arrive = (node: Element): TransitionConfig =>
    performance.now() - opener.closedAt < 400 ? fade(node, { duration: 200 }) : fly(node, { y: -(frame.gap + frame.h + 8), opacity: 1, duration: isStill() ? 0 : 320 });
</script>

<svelte:window onpointermove={move} onkeydown={key} />
<svelte:document onmouseleave={() => !isTauri && opener.pointer(false)} />

<div class="island" role="presentation" bind:this={root} bind:clientWidth={width} onpointerdowncapture={type}>
  {#if opener.open}
    <div class="panel" style:width="{PANEL.w}px" style:height="{PANEL.h}px" style:top="{frame.gap}px" in:unfold={{ duration: 300 }} out:unfold={{ duration: 200 }}>
      <Panel {tabs} {tab} call={talk} {audio} {song} now={second.ms} onpick={choose} onsettings={settings} />
    </div>
  {:else if topic && !small}
    <div class="closed" style:top="{frame.gap}px" in:arrive out:fade={{ duration: 120 }}>
      <Capsule {topic} call={talk} focus={focus.value} {song} now={second.ms} still={paused} {frame} minutes={countdown.minutes} {discreet} bind:width={capsule} bind:button onclick={press} onjoin={enter} />
    </div>
  {:else if floating}
    <button type="button" class="handle" style:width="{HANDLE.w}px" style:height="{HANDLE.h}px" aria-label={t('open')} title={t('open')} onclick={press}><i></i></button>
  {:else if topic}
    <div class="closed" transition:fade={{ duration: 200 }}><Line value={progress} alert={topic.kind === 'note'} still={paused} /></div>
  {/if}
  {#if !options.hover && !floating && !opener.open}
    <button type="button" class="edge" style:width="{EDGE.w}px" style:height="{EDGE.h}px" aria-label={t('open')} title={t('open')} onclick={press}></button>
  {/if}
  <div class="toasts" style:top="{below(shape)}px"><Toaster /></div>
</div>

<style>
  .island { position: absolute; inset: 0; pointer-events: none; }
  .panel, .closed, .handle, .edge, .toasts { position: absolute; left: 50%; translate: -50% 0; }
  .panel { pointer-events: auto; }
  .panel > :global(.glass) { height: 100%; }
  .closed { display: grid; justify-items: center; }
  .handle, .edge { top: 0; padding: 0; border: 0; background: none; pointer-events: auto; }
  .handle { display: grid; place-items: center; }
  .handle i { width: 48px; height: 4px; border-radius: 2px; background: var(--text); box-shadow: 0 0 0 1px rgb(var(--bg-rgb) / 0.4); opacity: 0.55; transition: opacity 0.15s; }
  .handle:hover i, .handle:focus-visible i { opacity: 1; }
  .toasts { width: 100%; }
  .toasts > :global(.stack) { position: static; }
</style>
