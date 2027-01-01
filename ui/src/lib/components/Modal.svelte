<script lang="ts">
  import type { Snippet } from 'svelte';
  import { returnFocus } from './focus.svelte';
  import Toaster from './Toaster.svelte';

  interface Props {
    title: string;
    /** For long texts and lists with several columns. */
    wide?: boolean;
    onclose: () => void;
    children: Snippet;
    actions?: Snippet;
  }
  let { title, wide = false, onclose, children, actions }: Props = $props();
  let dialog: HTMLDialogElement;
  /** A text that is marked with the mouse can end beside the dialog, and that must not close it. */
  let pressedBeside = false;
  returnFocus();
  $effect(() => {
    dialog.showModal();
    return () => dialog.close();
  });
</script>

<dialog
  bind:this={dialog}
  class={{ wide }}
  aria-label={title}
  oncancel={(e) => { e.preventDefault(); onclose(); }}
  onpointerdown={(e) => (pressedBeside = e.target === dialog)}
  onclick={(e) => pressedBeside && e.target === dialog && onclose()}
>
  <div class="inner">
    <h2>{title}</h2>
    <div class="body">{@render children()}</div>
    {#if actions}<footer>{@render actions()}</footer>{/if}
  </div>
  <Toaster inDialog />
</dialog>

<style>
  dialog {
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 18px;
    width: min(520px, 90vw);
    max-height: 85vh;
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 30px 80px rgb(0 0 0 / 0.45);
  }
  .wide { width: min(760px, 90vw); }
  dialog::backdrop { background: rgb(var(--bg-rgb) / 0.6); backdrop-filter: blur(6px); }
  /* Long content scrolls, title and buttons stay. */
  .inner { display: flex; flex-direction: column; gap: 16px; max-height: calc(85vh - 2px); padding: 24px; }
  .body { min-height: 0; margin: -4px -24px; padding: 4px 24px; overflow-y: auto; }
  h2 { font: 650 20px/1.2 var(--font-display); }
  footer { display: flex; justify-content: flex-end; gap: 8px; }
</style>
