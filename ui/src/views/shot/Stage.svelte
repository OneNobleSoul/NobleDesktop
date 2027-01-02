<script lang="ts">
  // The picture and everything that happens on it: drawing, cropping and zooming. Two canvases lie on top of each
  // other. The one below has the picture with its marks and only changes with them, the one above has what is being
  // drawn, so a 4K screen stays fluid.
  import { tick } from 'svelte';
  import { luminanceOf } from '$lib/glass/color';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Editor } from './editor.svelte';
  import { HANDLES, isInside, isSame, pulled, shifted, squared, straight, touched, whole, type Area, type Handle, type Mark, type Point } from './marks';
  import { roughColors, tileSize } from './mosaic';
  import { LINE, paint, paintAll } from './paint';
  import TextEntry from './TextEntry.svelte';

  interface Props {
    editor: Editor;
    picture: ImageBitmap;
    /** Pixels of the screen for one of the picture. */
    zoom: number | 'fit';
    /** The same, also while everything fits. */
    shown: number;
  }
  let { editor, picture, zoom = $bindable(), shown = $bindable() }: Props = $props();
  const t = translator({ label: ['Bild zum Bearbeiten', 'Picture to edit'] });

  /** Space around the picture. */
  const PAD = 16;
  const MAX_ZOOM = 8;
  /** A shorter way with the pointer is a click. In CSS pixels. */
  const CLICK = 4;
  /** Enough to find the colours of an area, however large it is. */
  const SAMPLE = 96;

  let scroller: HTMLDivElement;
  let sheet: HTMLDivElement;
  let base: HTMLCanvasElement;
  let overlay: HTMLCanvasElement;
  let free = $state({ w: 0, h: 0 });
  let dpr = $state(window.devicePixelRatio || 1);
  /** Is the mark being drawn a highlight, and on which ground? Only the page can blend it with the canvas below. */
  let blend = $state('normal');

  const all = $derived(whole(editor.size));
  /** What is to be seen. While cropping that is the whole picture again. */
  const view = $derived(editor.frame ? all : editor.doc.crop);
  const fit = $derived(Math.min(1, Math.max(0.02, Math.min(((free.w - 2 * PAD) * dpr) / view.w, ((free.h - 2 * PAD) * dpr) / view.h))));
  const factor = $derived(zoom === 'fit' ? fit : zoom);
  /** CSS pixels for one of the picture. */
  const scale = $derived(factor / dpr);
  const snap = (n: number) => Math.round(n * dpr) / dpr;
  const place = $derived.by(() => {
    const [w, h] = [view.w * scale, view.h * scale];
    return { w, h, left: snap(Math.max(PAD, (free.w - w) / 2)), top: snap(Math.max(PAD, (free.h - h) / 2)) };
  });
  const isWhole = $derived(!!editor.frame && isSame(editor.frame, all));
  $effect(() => { shown = factor; });

  const contextOf = (canvas: HTMLCanvasElement): CanvasRenderingContext2D => canvas.getContext('2d', { willReadFrequently: canvas !== overlay })!;

  // The marks that are on the lower canvas already.
  let painted: readonly Mark[] | undefined;
  $effect(() => {
    const { marks } = editor.doc;
    const ctx = contextOf(base);
    if (painted && painted.length <= marks.length && painted.every((mark, i) => mark === marks[i])) marks.slice(painted.length).forEach((mark) => paint(ctx, mark));
    else paintAll(ctx, picture, all, marks);
    painted = marks;
  });

  // Drawing ------------------------------------------------------------------------

  interface Drag {
    pointer: number;
    from: Point;
    /** The last place in the window. Scrolling moves the picture below it. */
    at: { clientX: number; clientY: number };
    isStraight: boolean;
    hasMoved: boolean;
    seed: number;
    /** While cropping: what is pulled, and the frame before. */
    crop?: { handle: Handle | 'move' | 'new'; frame: Area };
  }
  const probe = document.createElement('canvas');
  let drag: Drag | undefined;
  let waiting = 0;

  function toPicture({ clientX, clientY }: { clientX: number; clientY: number }): Point {
    const box = sheet.getBoundingClientRect();
    return { x: (clientX - box.left) / scale + view.x, y: (clientY - box.top) / scale + view.y };
  }
  const rounded = ({ x, y }: Point): Point => ({ x: Math.round(x), y: Math.round(y) });

  /** Some pixels of the area as it looks now, with the marks that are there. */
  function sample({ x, y, w, h }: Area): Uint8ClampedArray {
    [probe.width, probe.height] = [Math.min(w, SAMPLE), Math.min(h, SAMPLE)];
    const ctx = contextOf(probe);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(base, x, y, w, h, 0, 0, probe.width, probe.height);
    return ctx.getImageData(0, 0, probe.width, probe.height).data;
  }

  function isDark(pixels: Uint8ClampedArray): boolean {
    let light = 0;
    for (let i = 0; i < pixels.length; i += 4) light += luminanceOf([pixels[i]!, pixels[i + 1]!, pixels[i + 2]!]);
    return light / (pixels.length / 4) < 0.18;
  }

  function markOf({ from, at, isStraight, seed }: Drag): Mark | undefined {
    const { tool, color, width, size } = editor;
    const to = toPicture(at);
    if (tool === 'arrow' || tool === 'line') return { kind: tool, from: rounded(from), to: rounded(isStraight ? straight(from, to) : to), color, width };
    const area = touched(from, isStraight ? squared(from, to) : to, size);
    switch (tool) {
      case 'box': return { kind: tool, area, color, width };
      case 'black': return { kind: tool, area };
      case 'highlight': return { kind: tool, area, color, dark: isDark(sample(area)) };
      case 'mosaic': return { kind: tool, area, tile: tileSize(area, editor.scale), colors: roughColors(sample(area)), seed };
      default: return undefined;
    }
  }

  function cropTo({ from, at, isStraight, crop }: Drag): void {
    if (!crop) return;
    const to = toPicture(at);
    const { handle, frame } = crop;
    if (handle === 'new') editor.frame = touched(rounded(from), rounded(isStraight ? squared(from, to) : to), editor.size);
    else if (handle === 'move') editor.frame = shifted(frame, { x: to.x - from.x, y: to.y - from.y }, editor.size);
    else editor.frame = pulled(frame, handle, to, editor.size);
  }

  function clear(): CanvasRenderingContext2D {
    const ctx = contextOf(overlay);
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, overlay.width, overlay.height);
    return ctx;
  }

  function draw(): void {
    waiting = 0;
    if (!drag?.hasMoved) return;
    if (drag.crop) return cropTo(drag);
    const mark = markOf(drag);
    if (!mark) return;
    const ctx = clear();
    blend = mark.kind !== 'highlight' ? 'normal' : mark.dark ? 'screen' : 'multiply';
    const [sheetAt, stageAt] = [sheet.getBoundingClientRect(), overlay.getBoundingClientRect()];
    ctx.save();
    ctx.translate((sheetAt.left - stageAt.left) * dpr, (sheetAt.top - stageAt.top) * dpr);
    ctx.scale(factor, factor);
    ctx.translate(-view.x, -view.y);
    ctx.beginPath();
    ctx.rect(view.x, view.y, view.w, view.h);
    ctx.clip();
    paint(ctx, mark);
    ctx.restore();
  }
  /** Once for each picture of the screen, however fast the mouse is. */
  const soon = () => (waiting ||= requestAnimationFrame(draw));

  function begin(e: PointerEvent): void {
    // Only the scroll bars belong to the scroller itself, the room fills the rest.
    if (e.button !== 0 || !e.isPrimary || drag || e.target === scroller) return;
    const from = toPicture(e);
    if (editor.text) {
      const isDone = editor.isOpen;
      editor.settle();
      // The click only ended the text. Without one it chooses another place for it.
      if (isDone) return;
    }
    if (editor.tool === 'text') {
      if (!isInside(view, from)) return;
      const { x, y } = rounded(from);
      editor.text = { at: { x, y: Math.round(y - (editor.textSize * LINE) / 2) }, text: '' };
      return;
    }
    const handle = (e.target as HTMLElement).dataset.handle as Handle | undefined;
    const { frame } = editor;
    drag = {
      pointer: e.pointerId, from, at: e, isStraight: e.shiftKey, hasMoved: false, seed: crypto.getRandomValues(new Uint32Array(1))[0]!,
      crop: frame ? { frame, handle: handle ?? (!isWhole && isInside(frame, from) ? 'move' : 'new') } : undefined,
    };
    scroller.setPointerCapture(e.pointerId);
  }

  function move(e: PointerEvent): void {
    if (e.pointerId !== drag?.pointer) return;
    const from = toPicture(e);
    drag.at = e;
    drag.isStraight = e.shiftKey;
    drag.hasMoved ||= Math.hypot(from.x - drag.from.x, from.y - drag.from.y) * scale >= CLICK;
    soon();
  }

  function end(e: PointerEvent): void {
    if (e.pointerId !== drag?.pointer) return;
    move(e);
    const done = drag;
    if (!done.hasMoved) return void cancel();
    if (done.crop) cropTo(done);
    else {
      const mark = markOf(done);
      if (mark) editor.add(mark);
    }
    done.crop = undefined;
    cancel();
  }

  /** Gives up what is being drawn. False when there is nothing. */
  export function cancel(): boolean {
    if (!drag) return false;
    if (drag.crop) editor.frame = drag.crop.frame;
    drag = undefined;
    cancelAnimationFrame(waiting);
    waiting = 0;
    clear();
    blend = 'normal';
    return true;
  }

  function shift(e: KeyboardEvent): void {
    if (e.key !== 'Shift' || !drag) return;
    drag.isStraight = e.type === 'keydown';
    soon();
  }

  // Zoom ---------------------------------------------------------------------------

  /** Keeps the place below `at` where it is, or the middle. */
  export async function zoomTo(next: number | 'fit', at?: { clientX: number; clientY: number }): Promise<void> {
    const stage = scroller.getBoundingClientRect();
    const spot = at ?? { clientX: stage.left + free.w / 2, clientY: stage.top + free.h / 2 };
    const before = toPicture(spot);
    zoom = next;
    await tick();
    const box = sheet.getBoundingClientRect();
    scroller.scrollLeft += box.left + (before.x - view.x) * scale - spot.clientX;
    scroller.scrollTop += box.top + (before.y - view.y) * scale - spot.clientY;
  }

  /** One step closer or further away. Stops at 100 % and where everything fits. */
  export function zoomBy(steps: number, at?: { clientX: number; clientY: number }): void {
    let next = Math.min(MAX_ZOOM, factor * 1.25 ** steps);
    if ((factor < 1 && next > 1) || (factor > 1 && next < 1)) next = 1;
    void zoomTo(next <= fit && steps < 0 ? 'fit' : next, at);
  }

  function wheel(e: WheelEvent): void {
    if (!e.ctrlKey) return;
    e.preventDefault();
    if (e.deltaY) zoomBy(-Math.sign(e.deltaY), e);
  }
</script>

<svelte:window bind:devicePixelRatio={null, (ratio) => (dpr = ratio || 1)} onkeydown={shift} onkeyup={shift} />

<div class="stage">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class={['scroller', editor.tool, { fits: zoom === 'fit' }]} role="application" aria-label={t('label')}
    bind:this={scroller} bind:clientWidth={null, (w) => (free.w = w ?? 0)} bind:clientHeight={null, (h) => (free.h = h ?? 0)}
    onpointerdown={begin} onpointermove={move} onpointerup={end} onpointercancel={() => void cancel()} onlostpointercapture={() => void cancel()}
    onmousedown={(e) => e.preventDefault()} ondblclick={() => editor.frame && editor.applyCrop()} onscroll={() => drag && soon()} onwheel={wheel}
  >
    <div class="room" style:width="{place.left + place.w + PAD}px" style:height="{place.top + place.h + PAD}px">
      <div class="sheet" bind:this={sheet} style:left="{place.left}px" style:top="{place.top}px" style:width="{place.w}px" style:height="{place.h}px">
        <canvas
          bind:this={base} width={editor.size.width} height={editor.size.height} class={{ sharp: factor > 1.5 }}
          style:left="{-view.x * scale}px" style:top="{-view.y * scale}px" style:width="{editor.size.width * scale}px" style:height="{editor.size.height * scale}px"
        ></canvas>
        {#if editor.frame}
          {const { x, y, w, h } = $derived(editor.frame)}
          <i class="rest" style:left="{x * scale}px" style:top="{y * scale}px" style:width="{w * scale}px" style:height="{h * scale}px"></i>
        {/if}
        {#if editor.text}
          <TextEntry {editor} text={editor.text.text} left={(editor.text.at.x - view.x) * scale} top={(editor.text.at.y - view.y) * scale} {scale} />
        {/if}
      </div>
      {#if editor.frame}
        {const { x, y, w, h } = $derived(editor.frame)}
        <div class={['frame', { movable: !isWhole }]} style:left="{place.left + x * scale}px" style:top="{place.top + y * scale}px" style:width="{w * scale}px" style:height="{h * scale}px">
          {#each HANDLES as handle (handle)}<i class={handle} data-handle={handle}></i>{/each}
        </div>
      {/if}
    </div>
  </div>
  <canvas class="overlay" bind:this={overlay} width={Math.round(free.w * dpr)} height={Math.round(free.h * dpr)} style:width="{free.w}px" style:height="{free.h}px" style:mix-blend-mode={blend}></canvas>
</div>

<style>
  .stage { position: relative; min-height: 0; isolation: isolate; background: rgb(var(--text-rgb) / 0.05); }
  .scroller { position: absolute; inset: 0; overflow: auto; cursor: crosshair; touch-action: none; }
  .fits { overflow: hidden; }
  .text { cursor: text; }
  .room { position: relative; min-width: 100%; min-height: 100%; }
  /* `hidden` would still scroll when the caret leaves it. */
  .sheet { position: absolute; overflow: clip; box-shadow: 0 0 0 1px rgb(var(--text-rgb) / 0.18), 0 10px 30px rgb(0 0 0 / 0.25); }
  .sheet canvas { position: absolute; }
  .sharp { image-rendering: pixelated; }
  .overlay { position: absolute; inset: 0; pointer-events: none; }
  .rest { position: absolute; box-shadow: 0 0 0 99999px rgb(0 0 0 / 0.6); }
  .frame { position: absolute; outline: 1px solid #fff; box-shadow: 0 0 0 2px rgb(0 0 0 / 0.5); }
  .movable { cursor: move; }
  .frame i { position: absolute; width: 22px; height: 22px; margin: -11px; }
  .frame i::after { content: ''; position: absolute; inset: 5px; border: 1px solid rgb(0 0 0 / 0.6); border-radius: 3px; background: #fff; }
  .n, .s { left: 50%; cursor: ns-resize; }
  .e, .w { top: 50%; cursor: ew-resize; }
  .nw, .se { cursor: nwse-resize; }
  .ne, .sw { cursor: nesw-resize; }
  .frame .nw, .frame .n, .frame .ne { top: 0; }
  .frame .sw, .frame .s, .frame .se { top: 100%; }
  .frame .nw, .frame .w, .frame .sw { left: 0; }
  .frame .ne, .frame .e, .frame .se { left: 100%; }
</style>
