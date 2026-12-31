<script lang="ts">
  import Copy from '@lucide/svelte/icons/copy';
  import Minus from '@lucide/svelte/icons/minus';
  import Square from '@lucide/svelte/icons/square';
  import X from '@lucide/svelte/icons/x';
  import { call, isTauri } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { unsaved } from '$lib/state/unsaved.svelte';
  import { finishWork } from './state/closing';
  import { hub } from './state/hub.svelte';

  const t = translator({
    minimize: ['Minimieren', 'Minimise'],
    maximize: ['Maximieren', 'Maximise'],
    restore: ['Verkleinern', 'Restore'],
    close: ['Schließen', 'Close'],
  });

  let maximized = $state(false);

  const frame = () => import('@tauri-apps/api/window').then((m) => m.getCurrentWindow());

  $effect(() => {
    if (!isTauri) return;
    let stop: (() => void) | undefined;
    let gone = false;
    void frame().then(async (w) => {
      const read = async () => (maximized = await w.isMaximized());
      await read();
      const off = await w.onResized(() => void read());
      if (gone) off();
      else stop = off;
    });
    return () => {
      gone = true;
      stop?.();
    };
  });
  async function closing(e: { preventDefault: () => void }): Promise<void> {
    await finishWork();
    if (!unsaved.size) return;
    e.preventDefault();
    hub.closing = true;
    // Otherwise the app takes this page for crashed and removes the window.
    void call('hub_stays').catch((error: unknown) => console.error('hub_stays', error));
  }
  // Also covers Alt+F4, which takes no focus away from a text field first.
  $effect(() => {
    if (!isTauri) return;
    const listening = frame().then((w) => w.onCloseRequested(closing));
    return () => void listening.then((stop) => stop());
  });
</script>

<header data-tauri-drag-region>
  <span class="name" data-tauri-drag-region>
    <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3 16V4l14 12V4" /></svg>
    NobleDesktop
  </span>
  {#if isTauri}
    <div class="buttons">
      <button type="button" aria-label={t('minimize')} onclick={() => void frame().then((w) => w.minimize())}><Minus /></button>
      <button type="button" aria-label={t(maximized ? 'restore' : 'maximize')} onclick={() => void frame().then((w) => w.toggleMaximize())}>
        {#if maximized}<Copy />{:else}<Square />{/if}
      </button>
      <button type="button" class="close" aria-label={t('close')} onclick={() => void frame().then((w) => w.close())}><X /></button>
    </div>
  {/if}
</header>

<style>
  header { grid-area: title; display: flex; align-items: center; justify-content: space-between; height: 44px; }
  .name { display: flex; align-items: center; gap: 9px; height: 100%; padding-left: 20px; font: 650 14px/1 var(--font-display); }
  .name svg { width: 16px; fill: none; stroke: var(--accent); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; pointer-events: none; }
  .buttons { display: flex; align-self: start; }
  button { display: grid; place-items: center; width: 46px; height: 34px; padding: 0; border: 0; background: transparent; }
  button :global(svg) { width: 14px; height: 14px; stroke-width: 1.75; }
  button:hover { background: var(--press); }
  button:focus-visible { outline-offset: -3px; }
  .close:hover { background: #d8364b; color: #fff; }
</style>
