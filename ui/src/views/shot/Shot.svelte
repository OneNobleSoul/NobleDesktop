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
  import { Editor, MAX_MARKS } from './editor.svelte';
  import { flatten } from './export';
  import { commandOf } from './keys';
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
    ask: ['Bild verwerfen?', 'Discard the picture?'], askText: ['Deine Änderungen sind weder kopiert noch gespeichert.', 'Your changes are neither copied nor saved.'],
    keep: ['Weiter bearbeiten', 'Keep editing'], save: ['Speichern', 'Save'], discard: ['Verwerfen', 'Discard'],
  });

  let picture = $state.raw<ImageBitmap>();
  let editor = $state.raw<Editor>();
  let isGone = $state(false);
  let busy = $state(false);
  let asking = $state(false);
  let isMaximized = $state(false);
  let zoom = $state<number | 'fit'>('fit');
  let shown = $state(1);
  let stage = $state<ReturnType<typeof Stage>>();
  let hasFile = false;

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
  /** The app asks before the window goes, and answers a second question at once. So it has to hear every change. */
  const tell = () => call('shot_unsaved', { on: isUnsaved }).catch(logError);
  const isUnsaved = $derived(!!editor?.isUnsaved);

  $effect(() => void tell());
  $effect(() => on('shot:ask', async () => {
    await tell();
    if (isUnsaved) asking = true;
    else void close();
  }));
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
    else asking = isUnsaved;
  }
  async function leave(): Promise<void> {
    if (isTauri) await (await frame()).destroy();
    else asking = false;
  }
  /** The second answer: the user stays, so the app forgets that it wanted to end. */
  function keep(): void {
    asking = false;
    void tell();
  }

  // Copy and save ------------------------------------------------------------------

  async function deliver(send: (png: Uint8Array) => Promise<void>): Promise<boolean> {
    if (!editor || !picture || busy) return false;
    editor.settle();
    const { doc } = editor;
    busy = true;
    const done = await attempt(async () => {
      await send(await flatten(picture!, doc));
      return true;
    });
    busy = false;
    if (!done) return false;
    editor.finish(doc);
    // The app takes the picture for saved now, but the user may have gone on meanwhile.
    void tell();
    return true;
  }
  const copy = () => deliver(async (png) => {
    await call('shot_copy', png);
    toast(t('copied'));
  });
  const save = () => deliver(async (png) => {
    const path = await call('shot_save', png);
    toast(t(hasFile ? 'replaced' : 'saved'), { action: { label: t('reveal'), run: () => void attempt(() => call('reveal_path', { path })) } });
    hasFile = true;
  });
  const saveAndLeave = async () => ((await save()) ? leave() : keep());

  function keys(e: KeyboardEvent): void {
    const target = e.target instanceof Element ? e.target : document.body;
    const command = commandOf(e, !!target.closest('textarea'));
    if (!command) return;
    // A button that is not a tool keeps its key.
    if (command.do === 'apply' && (!editor?.frame || target.closest('button:not([aria-pressed])'))) return;
    // The dialog has keys of its own.
    if (asking && command.do !== 'nothing') return;
    e.preventDefault();
    if (!editor) return;
    switch (command.do) {
      case 'copy': void copy(); break;
      case 'save': void save(); break;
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
  <Toolbar {editor} {busy} {zoom} {shown} onzoom={(next) => void stage?.zoomTo(next)} oncopy={() => void copy()} onsave={() => void save()} />
  {#if editor && picture}
    <Stage bind:this={stage} {editor} {picture} bind:zoom bind:shown />
  {:else if isGone}
    <div class="note" role="alert"><p>{t('gone')}</p><Button onclick={() => void leave()}>{t('close')}</Button></div>
  {:else}
    <div class="note" role="status"><p>{t('loading')}</p></div>
  {/if}
</main>

{#if asking}
  <Modal title={t('ask')} onclose={keep}>
    <p>{t('askText')}</p>
    {#snippet actions()}
      <Button variant="danger" onclick={() => void leave()}>{t('discard')}</Button>
      <Button disabled={busy} onclick={() => void saveAndLeave()}>{t('save')}</Button>
      <!-- svelte-ignore a11y_autofocus -->
      <Button variant="primary" autofocus onclick={keep}>{t('keep')}</Button>
    {/snippet}
  </Modal>
{/if}
<Toaster />

<style>
  main { display: grid; grid-template-rows: 36px 44px 36px minmax(0, 1fr); height: 100%; background: var(--bg); color: var(--text); }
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
