<script lang="ts">
  // Handles around one widget in the edit mode: move, resize, options, remove.
  import Settings2 from '@lucide/svelte/icons/settings-2';
  import Trash from '@lucide/svelte/icons/trash';
  import IconButton from '$lib/components/IconButton.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Rect, WidgetInstance } from '$lib/types';
  import { widgetDef } from '$lib/widgets/registry';
  import type { Editor } from './editor.svelte';
  import { GRID, keepInside } from './layout';
  import { snapMove, snapResize } from './snapping';

  interface Props { widget: WidgetInstance; rect: Rect; area: Rect; editor: Editor }
  let { widget, rect, area, editor }: Props = $props();

  const t = translator({
    label: ['{name}. Pfeiltasten verschieben, mit Umschalt ändern sie die Größe, Enter öffnet die Optionen, Entf entfernt.', '{name}. Arrow keys move, with Shift they resize, Enter opens the options, Delete removes.'],
    options: ['Optionen', 'Options'],
    remove: ['Entfernen', 'Remove'],
    resize: ['Größe ändern', 'Resize'],
  });
  const name = $derived(local(widgetDef(widget.kind)?.name ?? widget.kind));
  const selected = $derived(editor.selected === widget.id);
  const dragging = $derived(editor.draft?.id === widget.id);
  /** The buttons sit above the widget, or inside when it touches the top of the screen. */
  const inside = $derived(rect.y - area.y < 48);

  let box: HTMLElement;
  let resizing = $state(false);
  let drag: { pointer: number; x: number; y: number; start: Rect; others: Rect[]; resize: boolean; moved: boolean } | null = null;
  const START_PX = 3;

  function down(e: PointerEvent, resize: boolean): void {
    if (e.button !== 0) return;
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    if (!selected) editor.panel = null;
    editor.selected = widget.id;
    drag = { pointer: e.pointerId, x: e.clientX, y: e.clientY, start: rect, others: editor.rects(widget.id), resize, moved: false };
  }

  function move(e: PointerEvent): void {
    if (!drag || e.pointerId !== drag.pointer) return;
    const dx = e.clientX - drag.x;
    const dy = e.clientY - drag.y;
    if (!drag.moved && Math.hypot(dx, dy) < START_PX) return;
    drag.moved = true;
    resizing = drag.resize;
    editor.panel = null;
    const { start, others } = drag;
    const wanted = drag.resize ? { ...start, w: start.w + dx, h: start.h + dy } : keepInside({ ...start, x: start.x + dx, y: start.y + dy }, area);
    // Alt switches the magnet off.
    const near = e.altKey ? [] : others;
    const snapped = drag.resize ? snapResize(wanted, near, area, editor.limits(widget.kind)) : e.altKey ? { rect: wanted, guides: [] } : snapMove(wanted, near, area);
    editor.draft = { id: widget.id, rect: drag.resize ? snapped.rect : keepInside(snapped.rect, area) };
    editor.guides = snapped.guides;
  }

  function up(e: PointerEvent): void {
    if (!drag || e.pointerId !== drag.pointer) return;
    const draft = editor.draft;
    if (e.type === 'pointerup' && drag.moved && draft) editor.place(widget.id, draft.rect);
    drag = null;
    // The corner takes the focus away, but the arrow keys should go on working.
    box.focus({ preventScroll: true });
    resizing = false;
    editor.draft = null;
    editor.guides = [];
  }

  /** The arrow keys always work on the marked widget. */
  function focused(): void {
    if (selected) return;
    editor.panel = null;
    editor.selected = widget.id;
  }

  function key(e: KeyboardEvent): void {
    if (e.key === 'Delete' || e.key === 'Backspace') editor.remove(widget.id);
    else if (e.key === 'Enter' || e.key === ' ') {
      editor.selected = widget.id;
      editor.panel = 'options';
    } else {
      const x = Number(e.key === 'ArrowRight') - Number(e.key === 'ArrowLeft');
      const y = Number(e.key === 'ArrowDown') - Number(e.key === 'ArrowUp');
      if (!x && !y) return;
      const step = e.altKey ? 1 : GRID;
      if (e.shiftKey) {
        const { min, max } = editor.limits(widget.kind);
        const clamp = (n: number, low: number, high: number) => Math.max(low, Math.min(high, n));
        const w = clamp(rect.w + x * step, min.w, Math.min(max.w, area.x + area.w - rect.x - GRID));
        const h = clamp(rect.h + y * step, min.h, Math.min(max.h, area.y + area.h - rect.y - GRID));
        editor.place(widget.id, { ...rect, w, h }, 'size');
      } else {
        editor.place(widget.id, keepInside({ ...rect, x: rect.x + x * step, y: rect.y + y * step }, area), 'move');
      }
      editor.selected = widget.id;
    }
    e.preventDefault();
    e.stopPropagation();
  }
  /** Coming from a right click or the gallery, the widget is ready for the keyboard at once. */
  const focusSelected = (el: HTMLElement) => {
    if (selected) el.focus({ preventScroll: true });
  };
</script>

<div
  bind:this={box} class={['box', { selected, dragging }]} role="button" tabindex="0" aria-pressed={selected} aria-label={t('label', { name })}
  onpointerdown={(e) => down(e, false)} onpointermove={move} onpointerup={up} onpointercancel={up} ondblclick={() => (editor.panel = 'options')} onkeydown={key} onfocus={focused}
  {@attach focusSelected}
></div>
<div class={['tools', { inside, show: selected && !dragging }]}>
  <span>{name}</span>
  <IconButton label={t('options')} size={30} active={selected && editor.panel === 'options'} onclick={() => { editor.selected = widget.id; editor.panel = editor.panel === 'options' ? null : 'options'; }}><Settings2 /></IconButton>
  <IconButton label={t('remove')} size={30} onclick={() => editor.remove(widget.id)}><Trash /></IconButton>
</div>
<div class={['corner', { show: selected }]} title={t('resize')} role="presentation" onpointerdown={(e) => down(e, true)} onpointermove={move} onpointerup={up} onpointercancel={up}></div>
{#if resizing}<output class="size">{rect.w} × {rect.h}</output>{/if}

<style>
  .box { position: absolute; inset: 0; border-radius: var(--radius); cursor: grab; touch-action: none; box-shadow: 0 0 0 1.5px rgb(var(--text-rgb) / 0.35); outline: none; transition: box-shadow 0.15s; }
  .box:hover { box-shadow: 0 0 0 2px rgb(var(--accent-rgb) / 0.7); }
  .selected, .box:focus-visible { box-shadow: 0 0 0 2.5px var(--accent), 0 0 0 6px rgb(var(--accent-rgb) / 0.22); }
  .dragging { cursor: grabbing; }
  .tools { position: absolute; right: 0; bottom: calc(100% + 9px); display: flex; align-items: center; gap: 2px; padding: 3px 3px 3px 12px; border-radius: 12px; background: var(--surface); color: var(--text); box-shadow: 0 0 0 1px var(--line), 0 8px 24px rgb(0 0 0 / 0.3); opacity: 0; visibility: hidden; transition: opacity 0.15s; }
  .tools span { margin-right: 6px; font-weight: 600; font-size: 13px; white-space: nowrap; }
  .tools.inside { bottom: auto; top: calc(100% + 9px); }
  .tools.show { opacity: 1; visibility: visible; }
  .corner { position: absolute; right: -11px; bottom: -11px; width: 30px; height: 30px; cursor: nwse-resize; touch-action: none; opacity: 0; }
  .corner::after { content: ''; position: absolute; inset: 7px; border-radius: 50%; background: var(--accent); box-shadow: 0 0 0 3px var(--bg); }
  .corner.show, .box:hover ~ .corner { opacity: 1; }
  .size { position: absolute; left: 50%; bottom: 10px; translate: -50% 0; padding: 3px 10px; border-radius: 8px; background: var(--surface); color: var(--text); font-size: 13px; font-weight: 600; font-variant-numeric: tabular-nums; pointer-events: none; box-shadow: 0 0 0 1px var(--line); }
</style>
