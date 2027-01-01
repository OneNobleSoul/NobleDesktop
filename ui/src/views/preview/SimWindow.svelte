<script lang="ts">
  // Frame of a simulated window. `bare` leaves the title bar to the content.
  import Copy from '@lucide/svelte/icons/copy';
  import Minus from '@lucide/svelte/icons/minus';
  import Square from '@lucide/svelte/icons/square';
  import X from '@lucide/svelte/icons/x';
  import type { Snippet } from 'svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Rect } from '$lib/types';

  interface Props {
    title: string;
    rect: Rect;
    z: number;
    focused: boolean;
    maximized: boolean;
    bare?: boolean;
    onfocus: () => void;
    onmove: (x: number, y: number) => void;
    onmaximize: () => void;
    onminimize?: () => void;
    onclose: () => void;
    children: Snippet;
  }
  let { title, rect, z, focused, maximized, bare = false, onfocus, onmove, onmaximize, onminimize, onclose, children }: Props = $props();
  const t = translator({ minimize: ['Minimieren', 'Minimise'], maximize: ['Maximieren', 'Maximise'], restore: ['Verkleinern', 'Restore'], close: ['Schließen', 'Close'] });

  let grab = $state.raw<{ x: number; y: number } | null>(null);
  function press(e: PointerEvent): void {
    if (e.button !== 0) return;
    grab = { x: e.clientX - rect.x, y: e.clientY - rect.y };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
</script>

<section
  class={['window', { focused, bare, maximized }]}
  aria-label={title}
  style:z-index={z}
  style:width="{rect.w}px"
  style:height="{rect.h}px"
  style:transform="translate({rect.x}px, {rect.y}px)"
  onpointerdowncapture={() => !focused && onfocus()}
>
  <header>
    <div class="grab" role="presentation" ondblclick={onmaximize} onpointerdown={press} onpointermove={(e) => grab && onmove(e.clientX - grab.x, e.clientY - grab.y)} onpointerup={() => (grab = null)} onpointercancel={() => (grab = null)}>
      {#if !bare}{title}{/if}
    </div>
    {#if onminimize}<button type="button" aria-label={t('minimize')} onclick={onminimize}><Minus /></button>{/if}
    <button type="button" aria-label={t(maximized ? 'restore' : 'maximize')} onclick={onmaximize}>{#if maximized}<Copy />{:else}<Square />{/if}</button>
    <button type="button" class="close" aria-label={t('close')} onclick={onclose}><X /></button>
  </header>
  <div class="content">{@render children()}</div>
</section>

<style>
  .window {
    /* Programs follow the light or dark mode of Windows, not the look. */
    --w-bg: light-dark(#fbfbfc, #1e2024); --w-bar: light-dark(#eceef1, #17191c); --w-text: light-dark(#22262c, #e6e8eb); --w-muted: light-dark(#666d77, #979da6); --w-line: light-dark(#e0e3e8, #2f3238);
    position: absolute; left: 0; top: 0; display: flex; flex-direction: column; border-radius: 8px; background: var(--w-bg); color: var(--w-text); overflow: hidden; pointer-events: auto;
    font-family: 'Segoe UI Variable', 'Segoe UI', 'Hanken Grotesk Variable', sans-serif;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.22), 0 8px 22px rgb(0 0 0 / 0.2); animation: open 0.18s var(--ease);
  }
  .focused { box-shadow: 0 0 0 1px rgb(0 0 0 / 0.3), 0 22px 60px rgb(0 0 0 / 0.38); }
  .maximized { border-radius: 0; }
  header { display: flex; flex: none; height: 34px; background: var(--w-bar); }
  .grab { flex: 1; min-width: 0; padding: 0 14px; font-size: 12.5px; line-height: 34px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; touch-action: none; }
  .window:not(.focused) .grab { color: var(--w-muted); }
  button { display: grid; place-items: center; width: 44px; height: 34px; padding: 0; border: 0; background: none; color: inherit; }
  button :global(svg) { width: 14px; height: 14px; stroke-width: 1.75; }
  button:hover { background: color-mix(in srgb, currentColor 14%, transparent); }
  button:focus-visible { outline-offset: -3px; }
  .close:hover { background: #d8364b; color: #fff; }
  .content { position: relative; flex: 1; min-height: 0; }
  .bare { background: var(--bg); font-family: var(--font); }
  .bare header { position: absolute; inset: 0 0 auto; z-index: 2; background: none; color: var(--text); }
  .bare .grab { height: 44px; }
  @keyframes open { from { opacity: 0; scale: 0.97; } }
</style>
