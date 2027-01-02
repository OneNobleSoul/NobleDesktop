<script lang="ts">
  // The window for one screenshot: draw on it, then copy or save it. Until then it is in no file.
  import Copy from '@lucide/svelte/icons/copy';
  import Minus from '@lucide/svelte/icons/minus';
  import Square from '@lucide/svelte/icons/square';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import Toaster from '$lib/components/Toaster.svelte';
  import { logError } from '$lib/errors';
  import { call, isTauri, on } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { Deliveries, type Way } from './deliveries.svelte';
  import { Editor, MAX_MARKS, type Loss } from './editor.svelte';
  import { flatten } from './export';
  import { commandOf } from './keys';
  import type { Doc } from './marks';
  import Stage from './Stage.svelte';
  import Toolbar from './Toolbar.svelte';

  const t = translator({
    title: ['Bildschirmfoto', 'Screenshot'],
    minimize: ['Minimieren', 'Minimise'], maximize: ['Maximieren', 'Maximise'], restore: ['Verkleinern', 'Restore'], close: ['Schließen', 'Close'],
    loading: ['Das Bild wird geladen', 'Loading the picture'],
    gone: ['Das Bild ist nicht mehr da.', 'The picture is no longer there.'],
    copied: ['Kopiert. Das Bild steht in keinem Verlauf.', 'Copied. The picture is in no history.'],
    saved: ['Gespeichert', 'Saved'], replaced: ['Datei ersetzt', 'File replaced'], reveal: ['Im Ordner zeigen', 'Show in folder'],
    full: ['Mehr als {n} Markierungen gehen nicht.', 'There can be at most {n} marks.'],
    ask: ['Bild verwerfen?', 'Discard the picture?'], askChanges: ['Änderungen verwerfen?', 'Discard the changes?'],
    picture: ['Das Bild ist weder kopiert noch gespeichert.', 'The picture is neither copied nor saved.'],
    changes: ['Deine Änderungen sind weder kopiert noch gespeichert.', 'Your changes are neither copied nor saved.'],
    file: ['Deine letzten Änderungen fehlen in der gespeicherten Datei.', 'Your latest changes are missing in the saved file.'],
    keep: ['Weiter bearbeiten', 'Keep editing'], save: ['Speichern', 'Save'], discard: ['Verwerfen', 'Discard'],
  });

  let picture = $state.raw<ImageBitmap>();
  let editor = $state.raw<Editor>();
  let isGone = $state(false);
  /** The question before the window goes, and what it is about. */
  let asking = $state<Loss>();
  let isMaximized = $state(false);
  let zoom = $state<number | 'fit'>('fit');
  let shown = $state(1);
  let stage = $state<ReturnType<typeof Stage>>();
  const deliveries = new Deliveries(send);

  async function load(): Promise<void> {
    const { url, width, height, scale } = await call('shot_open');
    const image = new Image();
    image.crossOrigin = 'anonymous';
    image.src = url;
    await image.decode();
    if (image.naturalWidth !== width || image.naturalHeight !== height) throw new Error('the picture has another size');
    picture = await createImageBitmap(image);
    editor = new Editor({ width, height }, scale, () => toast(t('full', { n: MAX_MARKS }), { tone: 'error' }));
  }
  load().catch((error: unknown) => {
    isGone = true;
    logError(error);
  });

  // Closing ------------------------------------------------------------------------

  const frame = () => import('@tauri-apps/api/window').then((m) => m.getCurrentWindow());
  /** Only this page knows, and the app lets the window go without a question when it says no. */
  const isUnsaved = $derived(deliveries.isBusy || !!editor?.loss);
  const tell = (stays = false) => call('shot_unsaved', { on: isUnsaved, stays }).catch(logError);

  $effect(() => void tell());
  $effect(() => on('shot:ask', ({ quitting }) => void answer(quitting)));
  // Saved after all, from the question or by a slow disk while it was open.
  $effect(() => { if (asking && !isUnsaved) void leave(); });
  $effect(() => {
    if (!isTauri) return;
    const listening = frame().then(async (w) => {
      const read = async () => { isMaximized = await w.isMaximized(); };
      await read();
      return w.onResized(() => void read());
    });
    return () => void listening.then((stop) => stop());
  });

  async function close(): Promise<void> {
    if (isTauri) await (await frame()).close();
    else await answer(false);
  }
  async function leave(): Promise<void> {
    if (isTauri) await (await frame()).destroy();
    else asking = undefined;
  }
  async function answer(quitting: boolean): Promise<void> {
    await tell();
    // Copying or saving may be all that is missing. But a disk that hangs must not keep the window for ever.
    await Promise.race([deliveries.done, new Promise((over) => setTimeout(over, 3000))]);
    if (asking) return;
    const loss = editor?.loss;
    // Who closes this window sees the picture, but who ends the app may have forgotten it.
    const isNeeded = quitting ? !!loss : !!loss && loss !== 'picture';
    if (isNeeded || deliveries.isBusy) asking = loss ?? 'picture';
    else await leave();
  }
  /** The user stays, so the app forgets that it wanted to end. */
  function keep(): void {
    asking = undefined;
    void tell(true);
  }

  // Copy and save ------------------------------------------------------------------

  async function send(way: Way, doc: Doc): Promise<boolean> {
    const worked = await attempt(async () => {
      const png = await flatten(picture!, doc);
      if (way === 'copy') {
        await call('shot_copy', png);
        toast(t('copied'));
      } else {
        const path = await call('shot_save', png);
        toast(t(editor!.hasFile ? 'replaced' : 'saved'), { action: { label: t('reveal'), run: () => void attempt(() => call('reveal_path', { path })) } });
      }
      return true;
    });
    if (worked) editor!.finish(way, doc);
    return !!worked;
  }
  async function deliver(way: Way): Promise<boolean> {
    if (!editor) return false;
    editor.settle();
    return deliveries.add(way, editor.doc);
  }
  const saveAndLeave = async () => { if (!(await deliver('save'))) keep(); };

  function keys(e: KeyboardEvent): void {
    const target = e.target instanceof Element ? e.target : document.body;
    const text = target.closest('textarea');
    const command = commandOf(e, !!text, !!text && text.selectionStart !== text.selectionEnd);
    if (!command) return;
    // A button keeps its key. Only the one that began the crop has nothing left to do.
    if (command.do === 'apply' && (!editor?.frame || target.closest('button:not([data-tool="crop"])'))) return;
    // The dialog has keys of its own.
    if (asking && command.do !== 'nothing') return;
    e.preventDefault();
    if (!editor) return;
    switch (command.do) {
      case 'copy': case 'save': void deliver(command.do); break;
      case 'undo': editor.undo(); break;
      case 'redo': editor.redo(); break;
      case 'use': editor.use(command.tool); break;
      case 'apply': editor.applyCrop(); break;
      case 'escape': if (!stage?.cancel()) editor.drop(); break;
      case 'fit': void stage?.zoomTo('fit'); break;
      case 'full': void stage?.zoomTo(1); break;
      case 'closer': stage?.zoomBy(1); break;
      case 'further': stage?.zoomBy(-1); break;
    }
  }
  /** The menu of the browser could load the page again, or copy the picture without its crop. */
  const menu = (e: Event) => !(e.target as Element).closest('textarea') && e.preventDefault();
</script>

<svelte:window onkeydown={keys} oncontextmenu={menu} />

<main>
  <header data-tauri-drag-region>
    <span class="name" data-tauri-drag-region>
      <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3 16V4l14 12V4" /></svg>
      {t('title')}
      {#if editor}<small data-tauri-drag-region>{editor.crop.w} × {editor.crop.h}</small>{/if}
    </span>
    <div class="buttons">
      <button type="button" aria-label={t('minimize')} onclick={() => void frame().then((w) => w.minimize())}><Minus /></button>
      <button type="button" aria-label={t(isMaximized ? 'restore' : 'maximize')} onclick={() => void frame().then((w) => w.toggleMaximize())}>
        {#if isMaximized}<Copy />{:else}<Square />{/if}
      </button>
      <button type="button" class="close" aria-label={t('close')} onclick={() => void close()}><X /></button>
    </div>
  </header>
  <Toolbar {editor} busy={deliveries.isBusy} {zoom} {shown} onzoom={(next) => void stage?.zoomTo(next)} oncopy={() => void deliver('copy')} onsave={() => void deliver('save')} />
  {#if editor && picture}
    <Stage bind:this={stage} {editor} {picture} bind:zoom bind:shown />
  {:else if isGone}
    <div class="note" role="alert"><p>{t('gone')}</p><Button onclick={() => void leave()}>{t('close')}</Button></div>
  {:else}
    <div class="note" role="status"><p>{t('loading')}</p></div>
  {/if}
</main>

{#if asking}
  <Modal title={t(asking === 'file' ? 'askChanges' : 'ask')} onclose={keep}>
    <p>{t(asking)}</p>
    {#snippet actions()}
      <Button variant="danger" onclick={() => void leave()}>{t('discard')}</Button>
      <Button disabled={deliveries.isBusy} onclick={() => void saveAndLeave()}>{t('save')}</Button>
      <!-- svelte-ignore a11y_autofocus -->
      <Button variant="primary" autofocus onclick={keep}>{t('keep')}</Button>
    {/snippet}
  </Modal>
{/if}
<Toaster />

<style>
  main { display: grid; grid-template: 36px 44px 36px minmax(0, 1fr) / minmax(0, 1fr); height: 100%; background: var(--bg); color: var(--text); }
  header { display: flex; align-items: center; justify-content: space-between; }
  .name { display: flex; align-items: center; gap: 9px; height: 100%; padding-left: 16px; font: 650 14px/1 var(--font-display); }
  .name svg { width: 16px; fill: none; stroke: var(--accent); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; pointer-events: none; }
  small { color: var(--muted); font: 500 13px/1 var(--font); font-variant-numeric: tabular-nums; }
  .buttons { display: flex; align-self: start; }
  .buttons button { display: grid; place-items: center; width: 46px; height: 32px; padding: 0; border: 0; background: transparent; }
  .buttons button :global(svg) { width: 14px; height: 14px; stroke-width: 1.75; }
  .buttons button:hover { background: var(--press); }
  .buttons button:focus-visible { outline-offset: -3px; }
  .buttons .close:hover { background: #d8364b; color: #fff; }
  .note { display: grid; place-content: center; justify-items: center; gap: 14px; color: var(--muted); }
</style>
