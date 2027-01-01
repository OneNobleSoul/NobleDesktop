<script lang="ts">
  // All widgets to choose from, drawn live with sample content.
  import Search from '@lucide/svelte/icons/search';
  import X from '@lucide/svelte/icons/x';
  import { returnFocus } from '$lib/components/focus.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { WidgetInstance } from '$lib/types';
  import { allWidgets, type WidgetDef } from '$lib/widgets/registry';
  import WidgetFrame from '$lib/widgets/WidgetFrame.svelte';

  interface Props { onpick: (kind: string) => void; onclose: () => void }
  let { onpick, onclose }: Props = $props();
  const t = translator({
    title: ['Widget hinzufügen', 'Add a widget'],
    search: ['Suchen', 'Search'],
    none: ['Kein Widget passt zu „{q}“.', 'No widget matches “{q}”.'],
    close: ['Schließen', 'Close'],
    own: ['Eigenes Widget', 'Custom widget'],
  });
  returnFocus();
  const STAGE = { w: 204, h: 140 };
  let query = $state('');
  const found = $derived.by(() => {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    return allWidgets().filter((d) => words.every((w) => `${local(d.name)} ${local(d.description)}`.toLowerCase().includes(w)));
  });
  const sample = (d: WidgetDef): WidgetInstance => ({ id: `sample-${d.kind}`, kind: d.kind, monitor: 0, x: 0, y: 0, ...d.size, config: {} });
  const scale = (d: WidgetDef): number => Math.min(0.85, STAGE.w / d.size.w, STAGE.h / d.size.h);
  const focus = (el: HTMLInputElement) => el.focus();
</script>

<div class="gallery" role="dialog" aria-label={t('title')}>
  <header>
    <h2>{t('title')}</h2>
    <label><Search aria-hidden="true" /><input bind:value={query} type="search" placeholder={t('search')} aria-label={t('search')} {@attach focus} onkeydown={(e) => { if (e.key === 'Enter' && found[0]) onpick(found[0].kind); }} /></label>
    <IconButton label={t('close')} onclick={onclose}><X /></IconButton>
  </header>
  <div class="grid">
    {#each found as d (d.kind)}
      <button type="button" onclick={() => onpick(d.kind)}>
        <span class="stage" style:height="{STAGE.h}px">
          <span style:width="{d.size.w * scale(d)}px" style:height="{d.size.h * scale(d)}px"><span class="scaled" style:transform="scale({scale(d)})"><WidgetFrame widget={sample(d)} material="flat" radius={20} /></span></span>
        </span>
        <b>{local(d.name)}</b>
        <small>{local(d.description)}</small>
        {#if d.guest}<small class="own">{t('own')}</small>{/if}
      </button>
    {:else}
      <p>{t('none', { q: query })}</p>
    {/each}
  </div>
</div>

<style>
  .gallery { position: absolute; z-index: 40; left: 50%; bottom: 88px; translate: -50% 0; display: flex; flex-direction: column; width: min(1060px, calc(100% - 48px)); height: min(600px, calc(100% - 128px)); border-radius: 22px; background: var(--bg); color: var(--text); box-shadow: 0 0 0 1px var(--line), 0 30px 80px rgb(0 0 0 / 0.5); overflow: hidden; }
  header { flex: none; display: flex; align-items: center; gap: 16px; padding: 18px 18px 14px 26px; }
  h2 { flex: 1; font: 650 21px/1.2 var(--font-display); letter-spacing: -0.01em; }
  label { display: flex; align-items: center; gap: 8px; width: 240px; height: 36px; padding: 0 12px; border-radius: 11px; background: var(--hover); color: var(--muted); }
  label:focus-within { box-shadow: 0 0 0 1.5px var(--accent); }
  label :global(svg) { flex: none; width: 16px; height: 16px; }
  input { flex: 1; min-width: 0; border: 0; padding: 0; outline: none; background: none; color: var(--text); appearance: none; }
  .grid { flex: 1; min-height: 0; overflow-y: auto; display: grid; grid-template-columns: repeat(auto-fill, minmax(228px, 1fr)); align-content: start; gap: 6px; padding: 0 14px 18px; }
  button { display: grid; justify-items: center; align-content: start; gap: 2px; padding: 12px 12px 14px; border: 0; border-radius: 18px; background: none; text-align: center; content-visibility: auto; contain-intrinsic-size: 228px 226px; }
  button:hover, button:focus-visible { background: var(--hover); }
  .stage { display: grid; place-items: center; width: 100%; margin-bottom: 10px; transition: transform 0.25s var(--ease); }
  button:hover .stage { transform: translateY(-3px); }
  .stage > span { display: block; }
  .scaled { display: block; width: 0; height: 0; transform-origin: 0 0; text-align: left; }
  b { font-weight: 650; }
  small { max-width: 26ch; font-size: 13px; line-height: 1.35; color: var(--muted); text-wrap: balance; }
  .own { color: var(--accent); }
  p { grid-column: 1 / -1; padding: 60px 0; text-align: center; color: var(--muted); }
</style>
