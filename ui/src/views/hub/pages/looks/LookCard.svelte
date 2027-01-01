<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Look } from '$lib/types';
  import MiniDesk from '../../mini/MiniDesk.svelte';
  import { reducedMotion } from '../../state/visuals.svelte';

  interface Props { look: Look; selected: boolean; active: boolean; onselect: () => void; onapply: () => void }
  let { look, selected, active, onselect, onapply }: Props = $props();
  const t = translator({ active: ['aktiv', 'active'], own: ['eigener', 'own'] });

  let live = $state(false);
  let card = $state<HTMLElement>();
  let wait: ReturnType<typeof setTimeout> | undefined;

  // Crossing the gallery with the mouse should not start every scene on the way.
  function enter(): void {
    if (!selected && !reducedMotion()) wait = setTimeout(() => (live = true), 220);
  }
  function leave(): void {
    clearTimeout(wait);
    live = false;
  }
  $effect(() => () => clearTimeout(wait));
  $effect(() => {
    if (selected) card?.scrollIntoView({ block: 'nearest' });
  });
</script>

<button bind:this={card} type="button" class="card" aria-pressed={selected} onclick={onselect} ondblclick={onapply} onpointerenter={enter} onpointerleave={leave}>
  <span class="screen"><MiniDesk appearance={look.appearance} live={live && !selected} /></span>
  <span class="name">
    {local(look.name)}
    {#if active}<em class="on"><Check />{t('active')}</em>{:else if !look.builtin}<em>{t('own')}</em>{/if}
  </span>
</button>

<style>
  /* The padding leaves room for the ring, which `content-visibility` would cut off otherwise. */
  .card { display: grid; gap: 9px; padding: 7px; border: 0; background: transparent; text-align: left; content-visibility: auto; contain-intrinsic-size: auto 170px; border-radius: var(--r-tile); }
  .screen { display: block; border-radius: var(--r-tile); overflow: hidden; transition: transform 0.25s var(--ease), box-shadow 0.2s; }
  button:hover .screen { transform: translateY(-2px); box-shadow: 0 10px 24px rgb(0 0 0 / 0.25); }
  button[aria-pressed='true'] .screen { box-shadow: 0 0 0 3px var(--surface), 0 0 0 6px var(--accent); transform: none; }
  .card:focus-visible { outline-offset: -2px; }
  .name { display: flex; align-items: baseline; gap: 8px; padding: 0 2px; font-weight: 600; font-size: 13.5px; }
  em { display: inline-flex; align-items: center; gap: 3px; margin-left: auto; font-style: normal; font-weight: 500; font-size: 12.5px; color: var(--muted); }
  .on { color: var(--accent); }
  em :global(svg) { width: 13px; height: 13px; stroke-width: 3; }
</style>
