<script lang="ts">
  // The widget layer of one monitor. Outside of the widgets the mouse goes through to Windows.
  import { untrack } from 'svelte';
  import { attempt, toasts } from '$lib/components/toast.svelte';
  import Toaster from '$lib/components/Toaster.svelte';
  import { call, on } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { refreshEnv, watchWorkArea } from '$lib/state/env.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Rect } from '$lib/types';
  import WidgetFrame from '$lib/widgets/WidgetFrame.svelte';
  import EditBox from './EditBox.svelte';
  import { Editor } from './editor.svelte';
  import Gallery from './Gallery.svelte';
  import { contentZoom, toRect, workArea } from './layout';
  import { longPress } from './longPress';
  import Options from './Options.svelte';
  import Toolbar from './Toolbar.svelte';

  const t = translator({
    empty: ['Hier ist noch Platz. Füge dein erstes Widget hinzu.', 'There is room here. Add your first widget.'],
  });

  const monitor = Number(new URLSearchParams(location.search).get('monitor')) || 0;
  const monitors = $derived(app.env.monitors);
  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);
  let editing = $state(false);

  const area = $derived(workArea(monitors.find((m) => m.index === monitor), { w: width, h: height }));
  const editor = new Editor(monitor, () => area);
  const active = $derived(enabled('widgets'));
  const placed = $derived(
    (active ? app.settings.appearance.widgets : [])
      .filter((w) => w.monitor === monitor)
      .map((widget) => ({ widget, rect: editor.draft?.id === widget.id ? editor.draft.rect : toRect(widget, area) })),
  );
  const current = $derived(placed.find((p) => p.widget.id === editor.selected));

  function setEditing(on: boolean): void {
    editing = on;
    if (!on) editor.reset();
  }
  function enter(id: string): void {
    if (editing) return;
    editor.selected = id;
    setEditing(true);
    void attempt(() => call('set_edit_mode', { on: true }));
  }
  function leave(): void {
    setEditing(false);
    void attempt(() => call('set_edit_mode', { on: false }));
  }

  $effect(() =>
    on('edit:mode', (on) => {
      // Without widgets there is nothing to edit, and the window must not catch the mouse.
      if (on && !untrack(() => active)) void attempt(() => call('set_edit_mode', { on: false }));
      else if (on !== untrack(() => editing)) setEditing(on);
    }),
  );
  $effect(() => {
    if (!active && untrack(() => editing)) leave();
  });

  watchWorkArea();
  /** The window covers the work area, so a new size means that this area has already changed. */
  function resized(): void {
    width = window.innerWidth;
    height = window.innerHeight;
    void refreshEnv();
  }

  const TOAST: Rect = { x: 0, y: 0, w: 560, h: 72 };
  let sent = '';
  $effect(() => {
    const regions: Rect[] = editing ? [{ x: 0, y: 0, w: width, h: height }] : placed.map((p) => ({ ...p.rect }));
    // A message with a button has to be clickable as well.
    const buttons = toasts.filter((x) => x.action).length;
    if (!editing && buttons) regions.push({ x: (width - TOAST.w) / 2, y: height - TOAST.h * buttons, w: TOAST.w, h: TOAST.h * buttons });
    const key = JSON.stringify(regions);
    if (key === sent) return;
    sent = key;
    void attempt(() => call('set_hit_regions', { regions }));
  });

  function key(e: KeyboardEvent): void {
    if (!editing) return;
    if (e.key === 'Escape') {
      if (editor.panel) editor.panel = null;
      else leave();
    } else if ((e.ctrlKey || e.metaKey) && !(e.target instanceof HTMLInputElement)) {
      const letter = e.key.toLowerCase();
      if (letter === 'z' && !e.shiftKey) editor.undo();
      else if (letter === 'y' || (letter === 'z' && e.shiftKey)) editor.redo();
      else return;
    } else return;
    e.preventDefault();
  }

  /** The desk stays behind all windows, so Windows does not give it the keyboard on a click. */
  function type(e: PointerEvent): void {
    const target = e.target as Element;
    if (target.closest('input, textarea, select, [contenteditable]')) void attempt(() => call('focus_window'));
  }

  function contextMenu(e: MouseEvent, id: string): void {
    // Text fields and marked text keep their menu with copy and paste.
    const target = e.target as Element;
    if (!editing && (target.closest('input, textarea') || window.getSelection()?.toString())) return;
    e.preventDefault();
    enter(id);
  }
</script>

<svelte:window onresize={resized} onkeydown={key} onpointerdowncapture={type} />

{#if active}
  <main class={{ editing }}>
    {#if editing}
      <div class="ground" role="presentation" style:left="{area.x}px" style:top="{area.y}px" style:width="{area.w}px" style:height="{area.h}px" onpointerdown={() => editor.close()} oncontextmenu={(e) => e.preventDefault()}></div>
    {/if}
    {#each placed as { widget, rect } (widget.id)}
      <div class={['place', { top: editor.selected === widget.id }]} role="presentation" style:left="{rect.x}px" style:top="{rect.y}px" style:width="{rect.w}px" style:height="{rect.h}px"
        oncontextmenu={(e) => contextMenu(e, widget.id)} {@attach longPress(() => enter(widget.id))}>
        <div inert={editing}><WidgetFrame widget={{ ...widget, w: rect.w, h: rect.h }} zoom={contentZoom(area)} interactive onconfig={editing ? (c) => editor.configure(widget.id, c) : undefined} /></div>
        {#if editing}<EditBox {widget} {rect} {area} {editor} />{/if}
      </div>
    {/each}
    {#if editing}
      {#each editor.guides as g (g.axis + g.at)}
        <i class={['guide', g.axis]} style:left="{g.axis === 'x' ? g.at : g.from}px" style:top="{g.axis === 'x' ? g.from : g.at}px" style:--length="{g.to - g.from}px"></i>
      {/each}
      {#if !placed.length && editor.panel !== 'gallery'}<p class="empty">{t('empty')}</p>{/if}
      {#if current && editor.panel === 'options'}<Options widget={current.widget} rect={current.rect} {area} {monitors} {editor} />{/if}
      {#if editor.panel === 'gallery'}<Gallery onpick={(kind) => editor.add(kind)} onclose={() => (editor.panel = null)} />{/if}
      <Toolbar {editor} ondone={leave} />
    {/if}
  </main>
{/if}
<div class={['messages', { raised: editing }]}><Toaster /></div>

<style>
  main { position: fixed; inset: 0; overflow: hidden; }
  .place { position: absolute; animation: arrive 0.35s ease-out; }
  @keyframes arrive { from { opacity: 0; } }
  .top { z-index: 20; }
  .ground {
    position: absolute; background-color: rgb(var(--bg-rgb) / 0.42);
    background-image: radial-gradient(circle, rgb(var(--text-rgb) / 0.2) 1px, transparent 1.5px);
    background-size: 32px 32px; background-position: -16px -16px;
    animation: arrive 0.2s ease-out;
  }
  .guide { position: absolute; z-index: 25; background: var(--accent2); pointer-events: none; }
  .guide.x { width: 1.5px; height: var(--length); margin-left: -0.75px; }
  .guide.y { height: 1.5px; width: var(--length); margin-top: -0.75px; }
  /* The transform makes the fixed messages relative to this box, so they stay above the toolbar. */
  .messages { position: fixed; inset: 0; z-index: 50; transform: translate(0); pointer-events: none; }
  .raised { bottom: 68px; }
  .empty { position: absolute; inset: 0; display: grid; place-content: center; font: 600 22px/1.3 var(--font-display); pointer-events: none; }
</style>
