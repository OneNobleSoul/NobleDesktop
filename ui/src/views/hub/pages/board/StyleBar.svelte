<script lang="ts">
  // Colour and size for the chosen tool, or for what is selected.
  import PaintBucket from '@lucide/svelte/icons/paint-bucket';
  import IconButton from '$lib/components/IconButton.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { BoardItem } from '$lib/types';
  import type { OpenBoard } from './openboard.svelte';
  import type { ShapeItem } from './geometry';
  import { INKS, lineColor, nearestStep, noteColor, sizeKind, sizeOf, type Ink, type Tone } from './ink';
  import { colorFor, kindOf, style } from './tools.svelte';

  interface Props { board: OpenBoard; tone: Tone }
  let { board, tone }: Props = $props();
  const t = translator({
    look: ['Farbe und Größe', 'Colour and size'], colors: ['Farbe', 'Colour'], sizes: ['Größe', 'Size'], filled: ['Fläche füllen', 'Fill the area'],
    ink: ['Schwarz oder Weiß', 'Black or white'], red: ['Rot', 'Red'], orange: ['Orange', 'Orange'], yellow: ['Gelb', 'Yellow'],
    green: ['Grün', 'Green'], blue: ['Blau', 'Blue'], violet: ['Violett', 'Violet'], pink: ['Pink', 'Pink'],
    small: ['Klein', 'Small'], medium: ['Mittel', 'Medium'], large: ['Groß', 'Large'],
  });
  const SIZES = [{ id: 'small', key: 'S' }, { id: 'medium', key: 'M' }, { id: 'large', key: 'L' }] as const;

  type Colored = Exclude<BoardItem, { type: 'image' }>;
  const isColored = (item: BoardItem): item is Colored => item.type !== 'image';
  const chosen = $derived(style.tool === 'select' ? board.chosen.filter(isColored) : []);
  const kind = $derived(chosen[0] ? sizeKind(chosen[0].type) : kindOf(style.tool));
  const color = $derived(chosen[0]?.color ?? (kind && colorFor(kind)));
  const step = $derived(kind && (chosen[0] ? nearestStep(kind, chosen[0].size) : style.size[kind]));
  const areas = $derived(chosen.filter((item): item is ShapeItem => item.type === 'rect' || item.type === 'ellipse'));
  const canFill = $derived(areas.length > 0 || style.tool === 'rect' || style.tool === 'ellipse');
  const filled = $derived(areas[0]?.filled ?? style.filled);

  export function useColor(ink: Ink): void {
    if (!kind) return;
    if (kind === 'sticky') style.noteColor = ink;
    else style.color = ink;
    if (chosen.length) board.replace(chosen.map((item) => ({ ...item, color: ink })));
  }
  export function useSize(next: number): void {
    if (!kind) return;
    style.size[kind] = next;
    if (chosen.length) board.replace(chosen.map((item) => ({ ...item, size: sizeOf(sizeKind(item.type), next) })));
  }
  export function toggleFill(): void {
    if (!canFill) return;
    const next = !filled;
    style.filled = next;
    if (areas.length) board.replace(areas.map((item) => ({ ...item, filled: next })));
  }
</script>

{#if kind}
  <div class="bar" role="toolbar" aria-label={t('look')}>
    <div role="group" aria-label={t('colors')}>
      {#each INKS as ink, i (ink)}
        <button
          type="button" class="ink" aria-pressed={color === ink} aria-label={t(ink)} title="{t(ink)} ({i + 1})" aria-keyshortcuts={String(i + 1)}
          style:--c={kind === 'sticky' ? noteColor(ink) : lineColor(ink, tone)} onclick={() => useColor(ink)}
        ></button>
      {/each}
    </div>
    <hr />
    <div role="group" aria-label={t('sizes')}>
      {#each SIZES as s, i (s.id)}
        <IconButton label={t(s.id)} title="{t(s.id)} ({s.key})" aria-keyshortcuts={s.key} aria-pressed={step === i} active={step === i} onclick={() => useSize(i)}><b style:--d="{[5, 9, 15][i]}px"></b></IconButton>
      {/each}
    </div>
    {#if canFill}
      <hr />
      <IconButton label={t('filled')} title="{t('filled')} (F)" aria-keyshortcuts="F" aria-pressed={filled} active={filled} onclick={toggleFill}><PaintBucket /></IconButton>
    {/if}
  </div>
{/if}

<style>
  [role='group'] { display: flex; align-items: center; }
  .ink { width: 28px; height: 32px; padding: 0; border: 0; background: transparent; display: grid; place-items: center; border-radius: 8px; }
  .ink::before { content: ''; width: 18px; height: 18px; border-radius: 50%; background: var(--c); box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.22); transition: transform 0.15s var(--ease); }
  .ink:hover::before { transform: scale(1.15); }
  .ink[aria-pressed='true']::before { box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.22), 0 0 0 2px var(--surface), 0 0 0 4px var(--accent); }
  b { width: var(--d); height: var(--d); border-radius: 50%; background: currentColor; }
</style>
