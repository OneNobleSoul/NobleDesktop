<script lang="ts">
  import ImageOff from '@lucide/svelte/icons/image-off';
  import { translator } from '$lib/state/i18n.svelte';
  import type { BoardItem } from '$lib/types';
  import { isDrawn, noteRadius, pathOf } from './draw';
  import { FILL, lineColor, noteColor, type Tone } from './ink';
  import { SMALL, type Pictures } from './pictures.svelte';
  import { FAMILY, layoutOf } from './text';

  interface Props {
    item: BoardItem;
    tone: Tone;
    pictures: Pictures;
    /** Pixels on the screen for one unit of the board. */
    scale: number;
    /** What is being done to the picture right now. */
    job?: string;
    /** The text is in a field on top of it at the moment. */
    editing?: boolean;
    /** Changes when the fonts have arrived. */
    fonts?: number;
  }
  let { item, tone, pictures, scale, job, editing = false, fonts = 0 }: Props = $props();
  const t = translator({ missing: ['Dieses Bild fehlt', 'This picture is missing'] });

  const picture = $derived(item.type === 'image' ? pictures.get(item.file) : undefined);
  const src = $derived(picture && item.type === 'image' && Math.max(item.w, item.h) * scale > SMALL * 1.2 ? picture.full : picture?.small);
  const path = $derived(isDrawn(item) ? pathOf(item) : undefined);
  const color = $derived('color' in item ? lineColor(item.color, tone) : '');
  const layout = $derived.by(() => {
    void fonts;
    return item.type === 'text' || item.type === 'sticky' ? layoutOf(item) : undefined;
  });
</script>

<div class={['item', item.type]} style:transform="translate({item.x}px, {item.y}px)">
  {#if item.type === 'image'}
    <div class={['picture', { failed: picture?.failed, busy: job }]} style:width="{item.w}px" style:height="{item.h}px" style:--u="{1 / scale}px">
      {#if picture?.failed}
        <span><ImageOff />{t('missing')}</span>
      {:else if src}
        <img data-id={item.id} {src} alt="" crossorigin="anonymous" decoding="sync" draggable="false" />
      {/if}
      {#if job}<strong>{job}</strong>{/if}
    </div>
  {:else if path && 'size' in item}
    <svg width="1" height="1" aria-hidden="true">
      <path
        d={path.d} fill={path.filled || ('filled' in item && item.filled) ? color : 'none'} fill-opacity={path.filled ? 1 : FILL}
        stroke={path.filled ? 'none' : color} stroke-width={item.size} stroke-linecap="round" stroke-linejoin="round"
      />
    </svg>
  {:else if layout && 'text' in item}
    <div
      class="words" style:width="{layout.width}px" style:height="{layout.height}px" style:padding="{layout.padding}px" style:font-family={FAMILY} style:font-size="{item.size}px"
      style:color={item.type === 'text' ? color : undefined} style:background={item.type === 'sticky' ? noteColor(item.color) : undefined}
      style:border-radius={item.type === 'sticky' ? `${noteRadius(item)}px` : undefined}
    >{editing ? '' : layout.lines.join('\n')}</div>
  {/if}
</div>

<style>
  .item { position: absolute; top: 0; left: 0; pointer-events: none; }
  svg { display: block; overflow: visible; }
  .picture { position: relative; background: rgb(128 128 128 / 0.16); }
  .picture:has(img) { background: none; }
  img { display: block; width: 100%; height: 100%; }
  .picture span, strong { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: calc(6 * var(--u)); font-size: calc(13 * var(--u)); text-align: center; }
  .picture span { color: rgb(128 128 128); }
  .picture span :global(svg) { width: calc(24 * var(--u)); height: calc(24 * var(--u)); }
  .busy img { opacity: 0.45; }
  strong {
    color: #fff; font-weight: 650; text-shadow: 0 0 calc(6 * var(--u)) rgb(0 0 0 / 0.9);
    background: linear-gradient(100deg, transparent 30%, rgb(var(--accent-rgb) / 0.5) 50%, transparent 70%) 0 0 / 250% 100%, rgb(0 0 0 / 0.35);
    animation: sweep 1.6s linear infinite;
  }
  @keyframes sweep { from { background-position: 150% 0; } to { background-position: -50% 0; } }
  .words { line-height: 1.3; font-weight: 600; white-space: pre; }
  .sticky .words { color: #23252d; box-shadow: 0 4px 14px rgb(0 0 0 / 0.22), 0 1px 2px rgb(0 0 0 / 0.16); }
</style>
