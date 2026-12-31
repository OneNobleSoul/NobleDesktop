<script lang="ts">
  // The surface of the board: shows the items and turns pointer events into gestures.
  import { tick, untrack } from 'svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { BoardItem } from '$lib/types';
  import type { OpenBoard } from './openboard.svelte';
  import { around, boxOf, handlesFor, handleSpot, isText, itemAt, toBoard, toScreen, zoomAt, type Box, type Handle, type Point, type Size } from './geometry';
  import { drawShape, drawStroke, erase, newText, pan, pick, pinch, REACH, resize, Sketch, type Gesture, type Pointer } from './gestures.svelte';
  import { lineColor, noteColor, type PaperStyle } from './ink';
  import Item from './Item.svelte';
  import Paper from './Paper.svelte';
  import type { Pictures } from './pictures.svelte';
  import { EVEN } from './stroke';
  import { FAMILY, fontOf, forgetLayouts, layoutOf, type TextItem } from './text';
  import { style } from './tools.svelte';

  interface Props {
    board: OpenBoard;
    pictures: Pictures;
    paper: PaperStyle;
    /** Work on single pictures, by id. */
    jobs: ReadonlyMap<string, string>;
    /** Space is held down. */
    grabbing: boolean;
    size: Size;
    sketch: Sketch;
    /** Last position of the pointer on the board, undefined outside. */
    pointer?: Point;
    /** Id of the text that is being written. */
    writing?: string;
  }
  let { board, pictures, paper, jobs, grabbing, size = $bindable(), sketch, pointer = $bindable(), writing = $bindable() }: Props = $props();
  const t = translator({
    label: ['Zeichenfläche', 'Canvas'],
    hint: ['Mit Strg und den Pfeiltasten links und rechts wählst du aus, mit den Pfeiltasten verschiebst du.', 'Select with Ctrl and the left and right arrow keys, move with the arrow keys.'],
    text: ['Text', 'Text'],
  });

  let root: HTMLDivElement;
  let field = $state<HTMLTextAreaElement>();
  let fonts = $state(0);
  let hovering = $state(false);
  /** While the view moves, the layer is only pushed around. Afterwards it is drawn again in full sharpness. */
  let gliding = $state(false);
  let sharpZoom = $state(untrack(() => board.view.zoom));
  let settle: ReturnType<typeof setTimeout> | undefined;

  const dpr = window.devicePixelRatio || 1;
  const snap = (n: number) => Math.round(n * dpr) / dpr;
  const camera = $derived(`translate(${snap(size.w / 2 - board.view.x * board.view.zoom)}px, ${snap(size.h / 2 - board.view.y * board.view.zoom)}px) scale(${board.view.zoom})`);

  $effect(() => {
    void board.view;
    untrack(() => (gliding = true));
    clearTimeout(settle);
    settle = setTimeout(() => {
      gliding = false;
      sharpZoom = board.view.zoom;
    }, 160);
    return () => clearTimeout(settle);
  });
  $effect(() => {
    // Line breaks were measured with a replacement font until this one has arrived.
    const renew = () => {
      forgetLayouts();
      fonts++;
    };
    void document.fonts?.load(fontOf(20)).then(renew);
    document.fonts?.addEventListener('loadingdone', renew);
    return () => document.fonts?.removeEventListener('loadingdone', renew);
  });
  export const focus = (): void => root.focus({ preventScroll: true });

  // Selection on the screen -------------------------------------------------------

  const onScreen = (b: Box): Box => ({ ...toScreen(board.view, size, b), w: b.w * board.view.zoom, h: b.h * board.view.zoom });
  const chosenBoxes = $derived.by(() => {
    void fonts;
    return board.chosen.map(boxOf);
  });
  const all = $derived(around(chosenBoxes));
  const outlines = $derived(
    chosenBoxes.length > 1 && !sketch.busy
      ? chosenBoxes.map(onScreen).map((b) => `M${b.x} ${b.y}h${b.w}v${b.h}h${-b.w}Z`).join('')
      : '',
  );
  const handles = $derived.by(() => {
    if (style.tool !== 'select' || !all || writing) return [];
    const [w, h] = [all.w * board.view.zoom, all.h * board.view.zoom];
    const only = board.chosen.length === 1 ? board.chosen[0] : undefined;
    return handlesFor(board.chosen)
      // Small things would disappear below their handles.
      .filter((id) => only?.type === 'arrow' || (id.length === 1 ? (id === 'n' || id === 's' ? w : h) > 72 : Math.max(w, h) > 48 || id === 'se'))
      .map((id) => ({ id, ...toScreen(board.view, size, handleSpot(all, id, only)) }));
  });
  const cursors: Record<Handle, string> = { nw: 'nwse-resize', se: 'nwse-resize', ne: 'nesw-resize', sw: 'nesw-resize', n: 'ns-resize', s: 'ns-resize', e: 'ew-resize', w: 'ew-resize', start: 'move', end: 'move' };

  // Writing -------------------------------------------------------------------------

  const written = $derived(board.items.find((item): item is TextItem => item.id === writing && isText(item)));
  const layout = $derived.by(() => {
    void fonts;
    return written ? layoutOf(written) : undefined;
  });
  let beforeWriting: ReturnType<OpenBoard['mark']> | undefined;

  export async function write(item: TextItem, isNew = false): Promise<void> {
    beforeWriting = board.mark();
    if (isNew) board.show([...board.items, item]);
    board.select([item.id]);
    writing = item.id;
    await tick();
    field?.focus({ preventScroll: true });
    field?.setSelectionRange(item.text.length, item.text.length);
  }
  function finishWriting(refocus = false): void {
    const item = written;
    const before = beforeWriting;
    if (!item || !before) return;
    writing = beforeWriting = undefined;
    // An empty text could never be found again. An empty note is still a note.
    if (item.type === 'text' && !item.text.trim()) board.show(board.items.filter((other) => other.id !== item.id));
    const isBack = board.items.length === before.items.length && board.items.every((other, i) => other === before.items[i]);
    if (isBack) board.items = before.items;
    board.commit(before);
    if (refocus) focus();
  }
  function typed(text: string): void {
    board.show(board.items.map((item) => (item === written ? { ...written, text } : item)));
  }
  $effect(() => {
    // Undo or another change can take the text away while it is open.
    if (writing && !written) writing = beforeWriting = undefined;
  });

  // Pointer -------------------------------------------------------------------------

  let gesture: Gesture | undefined;
  let owner = -1;
  let wantsText: TextItem | undefined;
  const fingers = new Map<number, Point>();
  let pinching: ReturnType<typeof pinch> | undefined;

  function pointOf(e: PointerEvent | MouseEvent): Pointer {
    const box = root.getBoundingClientRect();
    const screen = { x: e.clientX - box.left, y: e.clientY - box.top };
    const pressure = 'pointerType' in e && e.pointerType === 'pen' && e.pressure > 0 ? e.pressure : EVEN;
    return { ...toBoard(board.view, size, screen), screen, pressure, shift: e.shiftKey, alt: e.altKey };
  }

  function begin(e: PointerEvent): Gesture | undefined {
    const p = pointOf(e);
    if (e.button === 1 || grabbing) return pan(board, p.screen);
    const eraserEnd = e.pointerType === 'pen' && (e.buttons & 32) !== 0;
    if (eraserEnd || (style.tool === 'eraser' && e.button === 0)) return erase(board, sketch, p);
    if (e.button === 2) {
      const item = itemAt(board.items, p, REACH / board.view.zoom);
      if (!item || !board.selected.has(item.id)) board.select(item ? [item.id] : []);
      return undefined;
    }
    if (e.button !== 0) return undefined;
    const handle = (e.target as Element).closest<HTMLElement>('[data-handle]')?.dataset.handle as Handle | undefined;
    if (handle) return resize(board, sketch, handle, p);
    switch (style.tool) {
      case 'pen': return drawStroke(board, sketch, p);
      case 'rect':
      case 'ellipse':
      case 'arrow': return drawShape(board, sketch, style.tool, p);
      case 'text':
      case 'sticky': {
        const item = itemAt(board.items, p, 0);
        // The field opens when the button is up again, or the click would take the focus from it.
        wantsText = style.tool === 'text' && item && isText(item) ? (item as TextItem) : newText(style.tool, p);
        return { move: () => {}, end: () => {}, cancel: () => (wantsText = undefined) };
      }
      default: return pick(board, sketch, p);
    }
  }

  function down(e: PointerEvent): void {
    if ((e.target as Element).closest('textarea')) return;
    if (writing) finishWriting();
    focus();
    if (e.pointerType === 'touch') {
      fingers.set(e.pointerId, pointOf(e).screen);
      const [a, b] = [...fingers.values()];
      if (a && b) {
        stop();
        pinching ??= pinch(board, (at, factor) => zoom(at, factor), a, b);
        return;
      }
    }
    if (gesture) return;
    gesture = begin(e);
    if (!gesture) return;
    owner = e.pointerId;
    root.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent): void {
    const p = pointOf(e);
    pointer = p;
    if (fingers.has(e.pointerId)) {
      fingers.set(e.pointerId, p.screen);
      const [a, b] = [...fingers.values()];
      if (pinching && a && b) return pinching.move(a, b);
    }
    if (gesture && e.pointerId === owner) {
      // Several positions can arrive as one event. Fast strokes would get corners without them.
      const events = style.tool === 'pen' ? (e.getCoalescedEvents?.() ?? []) : [];
      gesture.move(events.length ? events.map(pointOf) : [p]);
    } else if (style.tool === 'select') {
      hovering = itemAt(board.items, p, REACH / board.view.zoom) !== undefined;
    }
  }
  function up(e: PointerEvent): void {
    fingers.delete(e.pointerId);
    if (fingers.size < 2) pinching = undefined;
    if (!gesture || e.pointerId !== owner) return;
    const done = gesture;
    gesture = undefined;
    done.end(pointOf(e));
    if (wantsText) {
      const item = wantsText;
      wantsText = undefined;
      style.tool = 'select';
      void write(item, !board.items.includes(item));
    }
  }
  /** Takes back what is going on. Returns whether there was anything. */
  export function stop(): boolean {
    const running = gesture;
    gesture = undefined;
    running?.cancel();
    return running !== undefined;
  }

  function twice(e: MouseEvent): void {
    if (style.tool !== 'select' || writing) return;
    const p = pointOf(e);
    const item = itemAt(board.items, p, REACH / board.view.zoom);
    if (item && isText(item)) void write(item as TextItem);
    else if (!item) void write(newText('text', p), true);
  }

  // View ----------------------------------------------------------------------------

  export function zoom(at: Point, factor: number): void {
    board.look(zoomAt(board.view, size, at, factor));
  }
  function wheel(e: WheelEvent): void {
    e.preventDefault();
    if (gesture && !grabbing) return;
    const unit = e.deltaMode === WheelEvent.DOM_DELTA_LINE ? 32 : 1;
    let [dx, dy] = [e.deltaX * unit, e.deltaY * unit];
    if (e.ctrlKey || e.metaKey) {
      // A notch of a wheel is large, the steps of a trackpad are small. The limit suits both.
      const step = Math.max(-60, Math.min(60, dy));
      zoom(pointOf(e).screen, Math.exp(-step * 0.0042));
      return;
    }
    if (e.shiftKey && !dx) [dx, dy] = [dy, 0];
    const { view } = board;
    board.look({ ...view, x: view.x + dx / view.zoom, y: view.y + dy / view.zoom });
  }

  const cursor = $derived(grabbing ? 'grab' : style.tool === 'select' ? (hovering ? 'move' : 'default') : style.tool === 'text' ? 'text' : style.tool === 'eraser' ? 'cell' : 'crosshair');
  const items = $derived<BoardItem[]>(sketch.item ? [...board.items, sketch.item] : board.items);
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="stage" bind:this={root} bind:clientWidth={size.w} bind:clientHeight={size.h} role="application" aria-label={t('label')} aria-describedby="board-hint" tabindex="0"
  style:cursor onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={(e) => { fingers.delete(e.pointerId); if (e.pointerId === owner) stop(); }}
  onpointerleave={() => (pointer = undefined)} onwheel={wheel} ondblclick={twice} oncontextmenu={(e) => e.preventDefault()}
  onmousedown={(e) => e.button === 1 && e.preventDefault()}
>
  <p id="board-hint" hidden>{t('hint')}</p>
  <Paper paper={board.paper} style={paper} view={board.view} {size} />
  {#if size.w}
    <div class={['world', { gliding }]} style:transform={camera}>
      {#each items as item (item.id)}
        <Item {item} tone={paper.tone} {pictures} scale={sharpZoom * dpr} job={jobs.get(item.id)} editing={item.id === writing} {fonts} />
      {/each}
      {#if written && layout}
        <textarea
          bind:this={field} value={written.text} aria-label={t('text')} spellcheck="false" maxlength={20000}
          style:transform="translate({written.x}px, {written.y}px)" style:width="{layout.width + (written.type === 'text' && !written.w ? written.size : 0)}px" style:height="{layout.height}px"
          style:padding="{layout.padding}px" style:font-family={FAMILY} style:font-size="{written.size}px" style:white-space={written.type === 'text' && !written.w ? 'pre' : 'pre-wrap'}
          style:color={written.type === 'sticky' ? '#23252d' : lineColor(written.color, paper.tone)} style:caret-color={written.type === 'sticky' ? '#23252d' : undefined}
          style:background={written.type === 'sticky' ? noteColor(written.color) : undefined}
          oninput={(e) => typed(e.currentTarget.value)} onblur={() => finishWriting()}
          onkeydown={(e) => { if (e.key === 'Escape' || (e.key === 'Enter' && e.ctrlKey)) { e.preventDefault(); e.stopPropagation(); finishWriting(true); } }}
        ></textarea>
      {/if}
    </div>
  {/if}

  {#if all && !writing}
    {const b = $derived(onScreen(all))}
    {#if board.chosen.length > 1 || board.chosen[0]?.type !== 'arrow'}
      <div class="chosen" style:transform="translate({b.x - 1}px, {b.y - 1}px)" style:width="{b.w + 2}px" style:height="{b.h + 2}px"></div>
    {/if}
    {#if outlines}<svg class="outlines" aria-hidden="true"><path d={outlines} /></svg>{/if}
  {/if}
  {#if !sketch.busy}
    {#each handles as h (h.id)}
      <i data-handle={h.id} class={{ side: h.id.length === 1 }} style:transform="translate({h.x}px, {h.y}px)" style:cursor={cursors[h.id]}></i>
    {/each}
  {/if}
  {#if sketch.frame}
    {const f = $derived(onScreen(sketch.frame))}
    <div class="frame" style:transform="translate({f.x}px, {f.y}px)" style:width="{f.w}px" style:height="{f.h}px"></div>
  {/if}
</div>

<style>
  .stage { position: absolute; inset: 0; overflow: hidden; touch-action: none; }
  .stage:focus-visible { outline-offset: -3px; }
  .world { position: absolute; top: 0; left: 0; width: 0; height: 0; transform-origin: 0 0; }
  .gliding { will-change: transform; }
  textarea { position: absolute; top: 0; left: 0; border: 0; border-radius: 6px; background: transparent; line-height: 1.3; font-weight: 600; resize: none; overflow: hidden; overflow-wrap: anywhere; }
  textarea:focus { outline: none; }
  .chosen, .frame, .outlines, i { position: absolute; top: 0; left: 0; }
  .chosen { border: 1.5px solid var(--accent); border-radius: 2px; pointer-events: none; }
  .frame { border: 1px solid var(--accent); background: rgb(var(--accent-rgb) / 0.12); pointer-events: none; }
  .outlines { width: 100%; height: 100%; pointer-events: none; }
  .outlines path { fill: none; stroke: rgb(var(--accent-rgb) / 0.6); stroke-width: 1; }
  i { width: 12px; height: 12px; margin: -6px; border: 1.5px solid var(--accent); border-radius: 50%; background: #fff; box-shadow: 0 1px 4px rgb(0 0 0 / 0.3); }
  i.side { width: 10px; height: 10px; margin: -5px; border-radius: 3px; }
  i::before { content: ''; position: absolute; inset: -8px; }
</style>
