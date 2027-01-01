<script module lang="ts">
  import type { BoardImage } from '$lib/types';

  /** Pictures that arrived just when their board closed. Those without a board go to the next one that opens. */
  let leftovers: { board: string; image: BoardImage }[] = [];
</script>

<script lang="ts">
  // One open board with its tools.
  import ImageDown from '@lucide/svelte/icons/image-down';
  import ImagePlus from '@lucide/svelte/icons/image-plus';
  import Images from '@lucide/svelte/icons/images';
  import Keyboard from '@lucide/svelte/icons/keyboard';
  import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import Maximize from '@lucide/svelte/icons/maximize';
  import Minus from '@lucide/svelte/icons/minus';
  import Plus from '@lucide/svelte/icons/plus';
  import Redo2 from '@lucide/svelte/icons/redo-2';
  import SwatchBook from '@lucide/svelte/icons/swatch-book';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import { untrack } from 'svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call, on } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';
  import { onFileDrop } from '$lib/tools/fileDrop';
  import { BOARD_PAPERS } from '$lib/types';
  import { reducedMotion } from '../../state/visuals.svelte';
  import { pickFile } from '../../util/files';
  import type { OpenBoard } from './openboard.svelte';
  import { drawPreview, exportPng } from './draw';
  import { around, boxOf, center, freeSpot, isImage, isText, masonry, moved, overlap, tidied, toBoard, viewOf, type Box, type ImageItem, type Point, type View } from './geometry';
  import { newText, Sketch } from './gestures.svelte';
  import { INKS, paperStyle } from './ink';
  import { CLIP, copies, newId, pack, unpack } from './items';
  import Menu from './Menu.svelte';
  import { addBlob, addPath, loadImage, Pictures } from './pictures.svelte';
  import SelectionBar, { type PictureAction } from './SelectionBar.svelte';
  import Shortcuts from './Shortcuts.svelte';
  import Stage from './Stage.svelte';
  import StyleBar from './StyleBar.svelte';
  import type { TextItem } from './text';
  import { style, TOOLS } from './tools.svelte';
  import WebPanel from './WebPanel.svelte';

  interface Props { opened: OpenBoard; onleave: () => void }
  let { opened, onleave }: Props = $props();
  const t = translator({
    back: ['Alle Pinnwände', 'All boards'], name: ['Name der Pinnwand', 'Name of the board'], unnamed: ['Ohne Namen', 'Untitled'],
    saved: ['Gesichert', 'Saved'], saving: ['Wird gesichert', 'Saving'], unsaved: ['Nicht gesichert', 'Not saved'],
    tools: ['Werkzeuge', 'Tools'],
    select: ['Auswählen', 'Select'], pen: ['Stift', 'Pen'], eraser: ['Radierer', 'Eraser'], text: ['Text', 'Text'], sticky: ['Zettel', 'Sticky note'],
    arrow: ['Pfeil', 'Arrow'], rect: ['Rechteck', 'Rectangle'], ellipse: ['Ellipse', 'Ellipse'], picture: ['Bild vom PC', 'Picture from this PC'],
    undo: ['Rückgängig', 'Undo'], redo: ['Wiederholen', 'Redo'], ctrl: ['Strg', 'Ctrl'],
    paper: ['Papier', 'Paper'], glass: ['Glas', 'Glass'], dark: ['Dunkel', 'Dark'], white: ['Weiß', 'White'], blueprint: ['Blaupause', 'Blueprint'], dots: ['Punkte', 'Dots'],
    tidy: ['Aufräumen', 'Tidy up'], tidyNone: ['Zum Aufräumen brauchst du mindestens zwei Bilder.', 'Tidying up takes at least two pictures.'],
    export: ['Als PNG speichern', 'Save as PNG'], exporting: ['Das Bild der Pinnwand entsteht', 'Drawing the picture of the board'],
    web: ['Bilder aus dem Netz', 'Pictures from the web'], keys: ['Maus und Tasten', 'Mouse and keys'],
    view: ['Ansicht', 'View'], zoomIn: ['Größer', 'Zoom in'], zoomOut: ['Kleiner', 'Zoom out'], actual: ['Auf 100 % stellen', 'Set to 100%'], all: ['Alles zeigen', 'Show everything'], home: ['Pos1', 'Home'],
    empty: ['Hier ist Platz für deine Ideen', 'Room for your ideas'],
    emptyText: ['Zieh Bilder hierher, füg sie mit Strg+V ein oder nimm links den Stift.', 'Drag pictures here, paste them with Ctrl+V, or take the pen on the left.'],
    drop: ['Loslassen zum Anheften', 'Release to pin'],
    pinned: ['{n} Bilder angeheftet', '{n} pictures pinned'], pinnedOne: ['Bild angeheftet', 'Picture pinned'],
    coming: ['Bilder werden angeheftet, noch {n}', 'Pinning pictures, {n} to go'], comingOne: ['Bild wird angeheftet', 'Pinning the picture'],
    savedFile: ['Gespeichert', 'Saved'], show: ['Zeigen', 'Show'], copied: ['Bild kopiert', 'Picture copied'],
    cutoutBusy: ['Hintergrund wird entfernt', 'Removing the background'], enlargeBusy: ['Bild wird vergrößert', 'Enlarging the picture'],
    enlarged: ['Das Bild hat jetzt {w} × {h} Pixel', 'The picture now has {w} × {h} pixels'],
    image: ['Bild', 'Picture'], stroke: ['Strich', 'Stroke'], chosen: ['{what} ausgewählt, {n} von {all}', '{what} selected, {n} of {all}'], chosenMany: ['{n} ausgewählt', '{n} selected'],
  });

  // The parent creates a new editor for every board.
  const board = untrack(() => opened);
  const pictures = new Pictures();
  const sketch = new Sketch();
  const jobs = new SvelteMap<string, string>();
  const paper = $derived(paperStyle(board.paper, app.settings.appearance.palette));

  let editor: HTMLDivElement;
  let desk: HTMLDivElement;
  let stage: Stage;
  let styles = $state<StyleBar>();
  let size = $state({ w: 0, h: 0 });
  let pointer = $state.raw<Point>();
  let grabbing = $state(false);
  let dropping = $state(false);
  let web = $state(false);
  let help = $state(false);
  let exporting = $state(false);
  /** Pictures that are still being copied into the folder of the boards. */
  let coming = $state(0);
  let gone = false;

  board.draw = () => {
    const shown = new Map(Array.from(desk.querySelectorAll<HTMLImageElement>('img[data-id]'), (img) => [img.dataset.id, img]));
    return drawPreview(board.items, paper, ({ id, file }) => {
      const image = shown.get(id);
      if (pictures.get(file).failed) return undefined;
      return image?.complete ? (image.naturalWidth ? image : undefined) : 'loading';
    });
  };
  $effect(() => {
    style.tool = 'select';
    stage.focus();
    untrack(() => void takeInbox());
    const stops = [
      on('board:inbox', () => void takeInbox()),
      onFileDrop({ hover: (over) => (dropping = over), drop: (paths, at) => void dropped(paths, at) }),
    ];
    return () => {
      gone = true;
      stops.forEach((stop) => stop());
      cancelAnimationFrame(glide);
      waiting.splice(0).forEach((go) => go());
      void board.close();
      pictures.close();
    };
  });

  // Things that arrive on their own wait until nothing is being dragged or written.
  // The gesture would put back the items it started with.
  let waiting: (() => void)[] = [];
  const quiet = () => new Promise<void>((done) => (!gone && (sketch.busy || board.writing) ? waiting.push(done) : done()));
  $effect(() => {
    if (!sketch.busy && !board.writing) waiting.splice(0).forEach((go) => go());
  });

  // Pictures ------------------------------------------------------------------------

  /** Longest side of a new picture on the board. */
  const NEW_SIDE = 360;
  const boxes = () => board.items.map(boxOf);
  const visible = (): Box => ({ ...toBoard(board.view, size, { x: 0, y: 0 }), w: size.w / board.view.zoom, h: size.h / board.view.zoom });

  /** Pins pictures around a point, or on a free spot near the middle. When it is too late for that, they wait for their `home`. */
  async function pin(images: BoardImage[], at?: Point, home = board.id): Promise<void> {
    await quiet();
    if (gone) leftovers.push(...images.map((image) => ({ board: home, image })));
    if (!images.length || gone) return;
    const side = Math.max(NEW_SIDE, 220 / board.view.zoom);
    const sized = images.map((image) => {
      const scale = Math.min(1, side / Math.max(image.width, image.height));
      return { id: newId(), type: 'image' as const, file: image.file, source: image.source, w: image.width * scale, h: image.height * scale };
    });
    const placed = sized.length > 1 ? masonry(sized, { x: 0, y: 0 }, 1.5) : sized.map((item) => ({ ...item, x: 0, y: 0 }));
    const area = around(placed)!;
    const corner = at ? { x: at.x - area.w / 2, y: at.y - area.h / 2 } : freeSpot(boxes(), area, center(visible()));
    if (!board.add(placed.map((item) => moved(item, corner.x, corner.y)))) return;
    style.tool = 'select';
    reveal({ ...area, ...corner });
  }
  /** Moves the view when something new is out of sight. */
  function reveal(area: Box): void {
    if (!overlap(visible(), area)) glideTo({ ...board.view, ...center(area) });
  }

  async function takeAll<T>(list: T[], add: (entry: T) => Promise<BoardImage>): Promise<BoardImage[]> {
    const images: BoardImage[] = [];
    coming += list.length;
    // One after another, because large photos need a lot of memory on the way.
    for (const entry of list) {
      const image = await attempt(() => add(entry));
      if (image) images.push(image);
      coming--;
    }
    return images;
  }
  async function dropped(paths: string[], at: Point): Promise<void> {
    board.finishWriting();
    const box = desk.getBoundingClientRect();
    const spot = toBoard(board.view, size, { x: at.x - box.left, y: at.y - box.top });
    await pin(await takeAll(paths, addPath), spot);
  }
  async function choose(): Promise<void> {
    const path = await pickFile('image');
    if (!path) return;
    board.finishWriting();
    await pin(await takeAll([path], addPath));
  }
  async function takeInbox(): Promise<void> {
    // The inbox forgets what it hands out, so it keeps the pictures until the board can take them.
    await quiet();
    if (gone) return;
    const own = leftovers.filter((other) => !other.board || other.board === board.id);
    leftovers = leftovers.filter((other) => !own.includes(other));
    const images = [...own.map((other) => other.image), ...((await attempt(() => call('board_inbox'))) ?? [])];
    await pin(images, undefined, '');
    if (gone || !images.length) return;
    void board.flush();
    toast(images.length === 1 ? t('pinnedOne') : t('pinned', { n: images.length }));
  }

  async function work(item: ImageItem, action: PictureAction): Promise<void> {
    const { file } = item;
    const name = board.name || t('image');
    if (action === 'source') return void attempt(() => call('open_url', { url: item.source }));
    if (action === 'save') return announce(await attempt(() => call('board_image_save', { file, name })));
    if (action === 'copy') return void ((await attempt(() => call('board_image_copy', { file }).then(() => true))) && toast(t('copied')));
    jobs.set(item.id, t(`${action}Busy`));
    const image = await attempt(() => call(action === 'cutout' ? 'board_image_cutout' : 'board_image_enlarge', { file }));
    await quiet();
    jobs.delete(item.id);
    const now = board.items.find((other) => other.id === item.id);
    // It may have been deleted meanwhile, or gone back to an earlier version.
    if (!image || gone || !now || !isImage(now) || now.file !== file) return;
    board.replace([{ ...now, file: image.file }]);
    if (action === 'enlarge') toast(t('enlarged', { w: formatNumber(image.width), h: formatNumber(image.height) }));
  }
  function announce(path: string | null | undefined): void {
    if (path) toast(t('savedFile'), { action: { label: t('show'), run: () => void attempt(() => call('reveal_path', { path })) } });
  }

  // Whole board -----------------------------------------------------------------------

  async function exportAll(): Promise<void> {
    if (exporting) return;
    exporting = true;
    toast(t('exporting'));
    const load = async (file: string) => loadImage(await call('board_image_url', { file })).catch(() => undefined);
    const path = await attempt(async () => call('board_export', { name: board.name, data: await exportPng(board.items, paper, load) }));
    exporting = false;
    announce(path);
  }
  let tidying = $state(false);
  function tidy(): void {
    board.finishWriting();
    const chosen = board.chosen.filter(isImage);
    const targets = chosen.length > 1 ? chosen : board.items.filter(isImage);
    if (targets.length < 2) return toast(t('tidyNone'));
    const ids = new Set(targets.map((item) => item.id));
    tidying = true;
    setTimeout(() => (tidying = false), 400);
    board.change(tidied(board.items, ids, size.w / Math.max(size.h, 1)), chosen.length > 1 ? ids : []);
    glideTo(viewOf(around(board.items.filter((item) => ids.has(item.id)).map(boxOf))!, size));
  }
  function duplicate(): void {
    if (board.selected.size) board.add(copies(board.chosen, 24, 24));
  }

  // View --------------------------------------------------------------------------------

  let glide = 0;
  function glideTo(to: View): void {
    cancelAnimationFrame(glide);
    if (reducedMotion()) return board.look(to);
    const from = board.view;
    const start = performance.now();
    const frame = (now: number) => {
      const share = Math.min(1, (now - start) / 240);
      const eased = 1 - (1 - share) ** 3;
      const zoom = from.zoom * (to.zoom / from.zoom) ** eased;
      board.look({ zoom, x: from.x + (to.x - from.x) * eased, y: from.y + (to.y - from.y) * eased });
      if (share < 1) glide = requestAnimationFrame(frame);
    };
    glide = requestAnimationFrame(frame);
  }
  const showAll = () => {
    const all = around(boxes());
    glideTo(all ? viewOf(all, size) : { x: 0, y: 0, zoom: 1 });
  };
  const zoomTo = (zoom: number) => glideTo({ ...board.view, zoom: Math.min(8, Math.max(0.05, zoom)) });

  // Keys and clipboard --------------------------------------------------------------------

  /** Keys belong to the board unless somebody writes, or something else has the focus. */
  const isOurs = (e: Event): boolean => {
    const target = e.target instanceof Element ? e.target : document.body;
    if (help || document.querySelector('dialog[open]') || target.closest('input, textarea, select, [contenteditable]')) return false;
    return target === document.body || editor.contains(target);
  };

  const steps: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

  function walk(by: number): void {
    const { items } = board;
    if (!items.length) return;
    const at = items.findIndex((item) => board.selected.has(item.id));
    const next = items[(at < 0 && by < 0 ? items.length - 1 : at + by + items.length) % items.length]!;
    board.select([next.id]);
    reveal(boxOf(next));
  }

  /** Returns whether the key did something. */
  function press(e: KeyboardEvent): boolean {
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    const step = steps[key];
    if (e.ctrlKey || e.metaKey) {
      if (step) return walk(step[0] || step[1]), true;
      switch (key) {
        case 'z': return e.shiftKey ? board.redo() : board.undo(), true;
        case 'y': return board.redo(), true;
        case 'a': return (style.tool = 'select'), board.select(board.items.map((item) => item.id)), true;
        case 'd': return duplicate(), true;
        case '+': case '=': return zoomTo(board.view.zoom * 1.25), true;
        case '-': return zoomTo(board.view.zoom / 1.25), true;
        case '0': return zoomTo(1), true;
        default: return false;
      }
    }
    if (e.altKey) return false;
    if (step) {
      if (!board.selected.size) return false;
      const by = Math.max(1, 1 / board.view.zoom) * (e.shiftKey ? 10 : 1);
      board.replace(board.chosen.map((item) => moved(item, step[0] * by, step[1] * by)), 'nudge');
      return true;
    }
    const [only] = board.chosen;
    switch (key) {
      case 'Escape':
        if (stage.stop()) return true;
        if (style.tool !== 'select') style.tool = 'select';
        else board.select([]);
        return true;
      case 'Delete': case 'Backspace': return board.removeChosen(), true;
      case 'PageUp': case 'PageDown':
        if (board.selected.size) board.restack(key === 'PageUp' ? 'front' : 'back');
        return true;
      case 'Home': return showAll(), true;
      case 'Enter': return only && board.chosen.length === 1 && isText(only) ? (void stage.write(only as TextItem), true) : false;
      case 's': case 'm': case 'l': return styles?.useSize('sml'.indexOf(key)), true;
      case 'f': return styles?.toggleFill(), true;
    }
    const ink = INKS[Number(key) - 1];
    if (ink) return styles?.useColor(ink), true;
    const tool = TOOLS.find((other) => other.key.toLowerCase() === key);
    if (tool) style.tool = tool.id;
    return tool !== undefined;
  }

  function keydown(e: KeyboardEvent): void {
    if (!isOurs(e) || (sketch.busy && e.key !== 'Escape')) return;
    const onButton = e.target instanceof Element && e.target.closest('button') !== null;
    if (onButton && (e.key === ' ' || e.key === 'Enter')) return;
    if (e.key === ' ') {
      grabbing = true;
      e.preventDefault();
    } else if (press(e)) e.preventDefault();
  }

  function copy(e: ClipboardEvent, cut: boolean): void {
    if (!isOurs(e) || !e.clipboardData || !board.selected.size || sketch.busy) return;
    e.preventDefault();
    const { board: data, text } = pack(board.chosen);
    e.clipboardData.setData(CLIP, data);
    e.clipboardData.setData('text/plain', text);
    if (cut) board.removeChosen();
  }
  async function paste(e: ClipboardEvent): Promise<void> {
    const data = e.clipboardData;
    if (!isOurs(e) || !data || sketch.busy) return;
    e.preventDefault();
    const at = pointer;
    const own = unpack(data.getData(CLIP));
    if (own.length) {
      const area = around(own.map(boxOf))!;
      const spot = at ?? center(visible());
      const middle = center(area);
      board.add(copies(own, spot.x - middle.x, spot.y - middle.y));
      style.tool = 'select';
      return;
    }
    const files = [...data.files].filter((file) => file.type.startsWith('image/'));
    if (files.length) {
      // Browsers put the address of a copied picture next to it.
      const source = new DOMParser().parseFromString(data.getData('text/html'), 'text/html').querySelector('img')?.src ?? '';
      await pin(await takeAll(files, (file) => addBlob(file, /^https?:/.test(source) ? source : '')), at);
      return;
    }
    const text = data.getData('text/plain').trim();
    if (!text) return;
    const item: TextItem = { ...newText('text', at ?? center(visible())), text: text.slice(0, 20_000) };
    // Long lines would run out of sight.
    board.add([boxOf(item).w > 480 ? { ...item, w: 480 } : item]);
    style.tool = 'select';
  }

  const spoken = $derived.by(() => {
    const [only] = board.chosen;
    if (!only) return '';
    if (board.chosen.length > 1) return t('chosenMany', { n: board.chosen.length });
    return t('chosen', { what: t(only.type), n: board.items.indexOf(only) + 1, all: board.items.length });
  });
  /** A click on a bar leaves the keyboard with the board. */
  const keepFocus = (e: MouseEvent) => {
    if (!(e.target instanceof HTMLInputElement)) e.preventDefault();
  };
</script>

<svelte:window onkeydown={keydown} onkeyup={(e) => e.key === ' ' && (grabbing = false)} onblur={() => (grabbing = false)} />
<svelte:document oncopy={(e) => copy(e, false)} oncut={(e) => copy(e, true)} onpaste={(e) => void paste(e)} />

<div class={['editor', { web }]} bind:this={editor}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class={['desk', { tidying }]} bind:this={desk}>
    <Stage bind:this={stage} {board} {pictures} {paper} {jobs} {grabbing} bind:size {sketch} bind:pointer />

    {#if !board.items.length && !sketch.busy}
      <div class="empty" style:color={paper.tone === 'dark' ? '#fff' : '#1f2430'}>
        <strong>{t('empty')}</strong><p>{t('emptyText')}</p>
        <div class="bar">
          {#if !web}<Button variant="primary" onclick={() => (web = true)}><Images />{t('web')}</Button>{/if}
          <Button variant="ghost" onclick={() => void choose()}><ImagePlus />{t('picture')}</Button>
        </div>
      </div>
    {/if}
    <p class="spoken" aria-live="polite">{spoken}</p>

    <div class={['bars', { away: sketch.busy }]} onmousedown={keepFocus}>
      <header>
        <div class="bar title">
          <IconButton label={t('back')} onclick={onleave}><LayoutGrid /></IconButton>
          <input value={board.name} aria-label={t('name')} placeholder={t('unnamed')} maxlength={80} spellcheck="false" oninput={(e) => board.rename(e.currentTarget.value)} onkeydown={(e) => { if (e.key === 'Enter' || e.key === 'Escape') stage.focus(); }} />
          <small class={{ problem: board.problem }} aria-live="polite" title={board.problem}>{t(board.problem ? 'unsaved' : board.dirty ? 'saving' : 'saved')}</small>
        </div>
        <div class="bar" role="toolbar" aria-label={t('view')}>
          <IconButton label={t('undo')} title="{t('undo')} ({t('ctrl')}+Z)" disabled={!board.canUndo} onclick={() => board.undo()}><Undo2 /></IconButton>
          <IconButton label={t('redo')} title="{t('redo')} ({t('ctrl')}+Y)" disabled={!board.canRedo} onclick={() => board.redo()}><Redo2 /></IconButton>
          <hr />
          <Menu label={t('paper')} icon={SwatchBook}>
            {#snippet children(close)}
              <div class="papers" role="group" aria-label={t('paper')}>
                {#each BOARD_PAPERS as id (id)}
                  {const look = $derived(paperStyle(id, app.settings.appearance.palette))}
                  <button type="button" aria-pressed={board.paper === id} onclick={() => { board.usePaper(id); close(); }}>
                    <i class={id} style:background-color={look.background} style:--c={look.pattern?.color}></i>{t(id)}
                  </button>
                {/each}
              </div>
            {/snippet}
          </Menu>
          <IconButton label={t('tidy')} onclick={tidy}><LayoutDashboard /></IconButton>
          <IconButton label={t('export')} disabled={exporting || !board.items.length} onclick={() => void exportAll()}><ImageDown /></IconButton>
          <IconButton label={t('web')} active={web} aria-pressed={web} onclick={() => (web = !web)}><Images /></IconButton>
          <hr />
          <IconButton label={t('keys')} onclick={() => (help = true)}><Keyboard /></IconButton>
        </div>
      </header>

      <div class="bar tools" role="toolbar" aria-label={t('tools')} aria-orientation="vertical">
        {#each TOOLS as tool (tool.id)}
          <IconButton
            label={t(tool.id)} title="{t(tool.id)} ({tool.key})" size={36} aria-keyshortcuts={tool.key} aria-pressed={style.tool === tool.id} class={style.tool === tool.id ? 'on' : ''}
            onclick={() => (style.tool = tool.id)}
          ><tool.icon /></IconButton>
        {/each}
        <hr />
        <IconButton label={t('picture')} size={36} onclick={() => void choose()}><ImagePlus /></IconButton>
      </div>

      <div class="styles"><StyleBar bind:this={styles} {board} tone={paper.tone} /></div>

      <div class="bar zoom" role="group" aria-label={t('view')}>
        <IconButton label={t('zoomOut')} title="{t('zoomOut')} ({t('ctrl')}+−)" onclick={() => zoomTo(board.view.zoom / 1.25)}><Minus /></IconButton>
        <button type="button" title={t('actual')} aria-label="{Math.round(board.view.zoom * 100)} %. {t('actual')}" onclick={() => zoomTo(1)}>{Math.round(board.view.zoom * 100)} %</button>
        <IconButton label={t('zoomIn')} title="{t('zoomIn')} ({t('ctrl')}++)" onclick={() => zoomTo(board.view.zoom * 1.25)}><Plus /></IconButton>
        <IconButton label={t('all')} title="{t('all')} ({t('home')})" onclick={showAll}><Maximize /></IconButton>
      </div>

      {#if board.chosen.length && !sketch.busy && !sketch.frame && !board.writing && style.tool === 'select'}
        <SelectionBar {board} {size} {jobs} onpicture={(item, action) => void work(item, action)} onduplicate={duplicate} />
      {/if}
    </div>

    {#if coming}<p class="bar coming" role="status">{coming === 1 ? t('comingOne') : t('coming', { n: coming })}</p>{/if}
    {#if dropping}<div class="drop"><strong class="bar">{t('drop')}</strong></div>{/if}
  </div>
  {#if web}<WebPanel onclose={() => { web = false; stage.focus(); }} />{/if}
</div>
{#if help}<Shortcuts onclose={() => (help = false)} />{/if}

<style>
  .editor { display: grid; grid-template-columns: minmax(0, 1fr); height: 100%; overflow: hidden; }
  .editor.web { grid-template-columns: minmax(0, 1fr) auto; }
  .desk { position: relative; min-width: 0; overflow: hidden; container: desk / inline-size; }
  .desk.tidying :global(.item) { transition: transform 0.35s var(--ease); }
  .bars { transition: opacity 0.15s; }
  .away { opacity: 0.25; pointer-events: none; }

  .desk :global(.bar) {
    display: flex; align-items: center; gap: 2px; padding: 5px; border-radius: var(--r-tile); background: var(--surface); color: var(--text);
    box-shadow: 0 0 0 1px var(--line), 0 8px 24px rgb(0 0 0 / 0.2); pointer-events: auto;
  }
  .desk :global(.bar hr) { align-self: stretch; width: 1px; height: auto; margin: 4px 5px; border: 0; background: var(--line); }
  header { position: absolute; inset: 12px 12px auto; display: flex; justify-content: space-between; gap: 12px; pointer-events: none; }
  .title { min-width: 120px; }
  .title input { field-sizing: content; min-width: 90px; max-width: 260px; height: 30px; padding: 0 8px; border: 0; border-radius: 7px; background: transparent; font: 650 15px/1 var(--font-display); text-overflow: ellipsis; }
  .title input:hover { background: var(--hover); }
  .title input:focus { outline: none; background: var(--press); }
  .title input::placeholder { color: var(--muted); }
  small { min-width: 13ch; padding-right: 8px; color: var(--muted); font-size: 12.5px; }
  small.problem { color: var(--bad); font-weight: 600; }
  .tools { position: absolute; left: 12px; top: 50%; flex-direction: column; translate: 0 -50%; }
  .desk .tools hr { width: auto; height: 1px; margin: 5px 4px; }
  .tools :global(.on) { background: var(--accent); color: var(--on-accent); }
  .styles { position: absolute; inset: auto 0 12px; display: flex; justify-content: center; pointer-events: none; }
  .zoom { position: absolute; right: 12px; bottom: 12px; }
  .zoom button:not(:global(.icon)) { min-width: 58px; height: 32px; padding: 0 4px; border: 0; border-radius: 8px; background: transparent; font-weight: 600; font-variant-numeric: tabular-nums; }
  .zoom button:not(:global(.icon)):hover { background: var(--hover); }
  .papers { display: grid; gap: 2px; width: 156px; }
  .papers button { display: flex; align-items: center; gap: 10px; height: 38px; padding: 0 8px; border: 0; border-radius: 9px; background: transparent; font-weight: 600; }
  .papers button:hover { background: var(--hover); }
  .papers button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.2); }
  .papers i { width: 34px; height: 24px; border-radius: 6px; box-shadow: inset 0 0 0 1px var(--line); }
  .papers .glass { background-image: linear-gradient(135deg, rgb(var(--accent-rgb) / 0.6), transparent 60%, rgb(var(--accent2-rgb) / 0.5)); }
  .papers .blueprint { background-image: linear-gradient(rgb(255 255 255 / 0.25) 1px, transparent 1px), linear-gradient(90deg, rgb(255 255 255 / 0.25) 1px, transparent 1px); background-size: 8px 8px; }
  .papers .dots { background-image: radial-gradient(circle, var(--c) 0.8px, transparent 1.2px); background-size: 7px 7px; }
  .empty { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 6px; padding: 0 90px; text-align: center; pointer-events: none; }
  .empty > :not(.bar) { opacity: 0.8; }
  .empty strong { font: 650 22px/1.3 var(--font-display); }
  .empty p { max-width: 44ch; text-wrap: balance; }
  .desk .empty .bar { margin-top: 12px; gap: 4px; }
  /* Most pictures are in before anybody could read it. */
  .desk .coming { position: absolute; top: 66px; left: 50%; padding: 9px 16px; font-weight: 600; translate: -50%; animation: appear 0.2s 0.4s backwards; }
  @keyframes appear { from { opacity: 0; } }
  .spoken { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .drop { position: absolute; inset: 10px; display: grid; place-items: center; border: 2px dashed var(--accent); border-radius: var(--r-tile); background: rgb(var(--accent-rgb) / 0.14); pointer-events: none; }
  .desk .drop strong { padding: 12px 22px; font: 650 18px/1.3 var(--font-display); }
  @container desk (max-width: 760px) {
    .styles { bottom: 66px; }
    small:not(.problem) { display: none; }
  }
</style>
