<script lang="ts">
  import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { enabled } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { flag } from '../config';
  import { mosaic } from '../data/mosaic';
  import { MAX_PICTURES, useBoardPictures } from '../data/sources';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    off: ['Die Pinnwände sind ausgeschaltet.', 'The boards are switched off.'],
    empty: ['Auf deinen Pinnwänden ist noch nichts.', 'There is nothing on your boards yet.'],
    open: ['Pinnwand öffnen', 'Open board'],
    failed: ['Deine Pinnwände konnten nicht geladen werden.', 'Your boards could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
  });
  const GAP = 3;
  /** Area for one picture, so that each stays large enough to be recognised. A strip gets as many as fit side by side. */
  const ROOM = 23_000;

  const live = useBoardPictures(() => enabled('board'));
  /** Pictures that were deleted or cannot be read. */
  let broken = $state.raw<string[]>([]);
  const amount = $derived(Math.min(MAX_PICTURES, Math.max(1, ...[(widget.w * widget.h) / ROOM, widget.w / widget.h, widget.h / widget.w].map(Math.round))));
  const pictures = $derived(live.value.filter(({ url }) => !url || !broken.includes(url)).slice(0, amount));
  const tiles = $derived(mosaic(pictures.map((p) => p.ratio), widget.w, widget.h, GAP));
  const open = () => void attempt(() => call('open_hub', { page: 'board' }));
</script>

<ModuleGate module="board" icon={LayoutDashboard} off={t('off')}>
  {#if pictures.length}
    <button type="button" class="board" aria-label={t('open')} title={t('open')} onclick={open}>
      {#each pictures as { id, url }, i (id)}
        {const tile = $derived(tiles[i]!)}
        <span class="tile" style="left:{tile.x}%;top:{tile.y}%;width:{tile.w}%;height:{tile.h}%">
          {#if url}<img src={url} alt="" draggable="false" loading="lazy" onerror={() => (broken = [...broken, url])} />{:else}<span class="sample" style:--i={i}></span>{/if}
        </span>
      {/each}
      {#if flag(widget, 'name') && pictures[0]?.board}<span class="name">{pictures[0].board}</span>{/if}
    </button>
  {:else if live.status === 'error'}
    <div class="empty"><Hint icon={LayoutDashboard} text={t('failed')} action={{ label: t('retry'), run: live.reload }} /></div>
  {:else if live.status === 'ready'}
    <div class="empty"><Hint icon={LayoutDashboard} text={t('empty')} action={{ label: t('open'), run: open }} /></div>
  {/if}
</ModuleGate>

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .board { position: absolute; inset: 0; width: 100%; padding: 0; border: 0; border-radius: inherit; background: none; color: inherit; text-align: left; }
  .board:focus-visible { outline-offset: -4px; }
  .tile { position: absolute; overflow: hidden; background: rgb(var(--text-rgb) / 0.08); }
  img, .sample { display: block; width: 100%; height: 100%; object-fit: cover; transition: scale 0.6s cubic-bezier(0.2, 0, 0.1, 1); }
  .tile:hover img { scale: 1.05; }
  .sample { background: radial-gradient(circle at calc(25% + var(--i) * 13%) 32%, rgb(255 255 255 / 0.55) 0 9%, transparent 9.5%), linear-gradient(168deg, transparent 58%, rgb(var(--bg-rgb) / 0.45) 58.5%), linear-gradient(calc(150deg + var(--i) * 41deg), color-mix(in oklch, var(--accent) calc(100% - var(--i) * 22%), var(--accent2)), color-mix(in oklch, var(--accent2) calc(95% - var(--i) * 17%), var(--surface))); }
  .name { position: absolute; left: 8px; bottom: 8px; max-width: calc(100% - 16px); padding: 3px 10px; border-radius: 8px; background: rgb(var(--bg-rgb) / 0.78); color: var(--text); font-size: 12.5px; font-weight: 650; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  @container (max-height: 119px) { .name { display: none; } }
</style>
