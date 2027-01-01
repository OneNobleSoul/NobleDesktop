<script module lang="ts">
  /** The open dialogs of this window, the one on top is the last. */
  const dialogs = $state<symbol[]>([]);
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { fly } from 'svelte/transition';
  import { dismiss, toasts } from './toast.svelte';

  interface Props {
    /** Part of a dialog. That covers everything outside of it, and nothing there can be clicked. */
    inDialog?: boolean;
  }
  let { inDialog = false }: Props = $props();

  const me = Symbol('dialog');
  onMount(() => {
    if (!inDialog) return;
    dialogs.push(me);
    return () => dialogs.splice(dialogs.indexOf(me), 1);
  });
  const rise = () => (matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 16);
  const isFront = $derived(inDialog ? dialogs.at(-1) === me : !dialogs.length);
</script>

<div class="stack" role="status" aria-live="polite">
  {#if isFront}
    {#each toasts as t (t.id)}
      <div class={['toast', { error: t.tone === 'error' }]} transition:fly={{ y: rise(), duration: 180 }}>
        <span>{t.text}</span>
        {#if t.action}<button type="button" onclick={() => { t.action?.run(); dismiss(t.id); }}>{t.action.label}</button>{/if}
      </div>
    {/each}
  {/if}
</div>

<style>
  .stack { position: fixed; inset: auto 0 20px; display: grid; gap: 8px; justify-items: center; pointer-events: none; z-index: 50; }
  .toast {
    display: flex; align-items: center; gap: 14px; max-width: min(560px, 90vw); padding: 10px 16px;
    border-radius: 12px; background: var(--text); color: var(--bg); font-weight: 550; pointer-events: auto;
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.35);
  }
  .error { background: #e2485c; color: #fff; }
  /* An error can be one long path. */
  span { overflow-wrap: anywhere; }
  button { flex: none; border: 0; padding: 4px 8px; border-radius: 7px; background: rgb(127 127 127 / 0.25); color: inherit; font-weight: 700; }
</style>
