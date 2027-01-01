<script lang="ts">
  // Area shows size. Folders wear the accent, files the second accent, the summed up rest stays grey.
  // The list next to it is the readable version of the same numbers.
  import { formatBytes, formatNumber, translator } from '$lib/state/i18n.svelte';
  import type { DiskNode } from '$lib/types';
  import { percent } from '../../util/format';
  import { REST } from './paths';
  import { squarify } from './squarify';

  interface Props { nodes: DiskNode[]; total: number; hovered: string | null; onhover: (path: string | null) => void; onopen: (node: DiskNode) => void }
  let { nodes, total, hovered, onhover, onopen }: Props = $props();

  const t = translator({
    label: ['Belegung nach Ordnern', 'Usage by folder'], files: ['{n} Dateien', '{n} files'], rest: ['Alles Kleinere', 'Everything smaller'],
    open: ['{name}, {size}, öffnen', '{name}, {size}, open'], file: ['{name}, {size}', '{name}, {size}'],
  });

  let width = $state(0);
  let height = $state(0);
  let pointer = $state({ x: 0, y: 0 });
  const tiles = $derived(squarify(nodes, (n) => n.bytes, width, height));
  const active = $derived(nodes.find((n) => n.path === hovered));
  const nameOf = (n: DiskNode) => (n.name === REST ? t('rest') : n.name);
  const kind = (n: DiskNode) => (n.name === REST ? 'rest' : n.isDir ? 'dir' : 'file');

  function move(e: PointerEvent): void {
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
    pointer = { x: e.clientX - box.left, y: e.clientY - box.top };
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="map" role="group" aria-label={t('label')} bind:clientWidth={width} bind:clientHeight={height} onpointermove={move} onpointerleave={() => onhover(null)}>
  {#each tiles as tile (tile.item.path)}
    {const node = $derived(tile.item)}
    <button
      type="button"
      class={[kind(node), { hot: hovered === node.path }]}
      style:left="{tile.x}px" style:top="{tile.y}px" style:width="{Math.max(1, tile.w - 2)}px" style:height="{Math.max(1, tile.h - 2)}px"
      disabled={kind(node) === 'rest'}
      aria-label={t(node.isDir ? 'open' : 'file', { name: nameOf(node), size: formatBytes(node.bytes) })}
      onpointerenter={() => onhover(node.path)} onfocus={() => onhover(node.path)} onblur={() => onhover(null)}
      onclick={() => node.isDir && onopen(node)}
    >
      {#if tile.w > 74 && tile.h > 44}
        <strong style:font-size="{Math.min(24, Math.max(13, Math.sqrt(tile.w * tile.h) / 13))}px">{nameOf(node)}</strong>
        <span>{formatBytes(node.bytes)}</span>
      {/if}
    </button>
  {/each}
  {#if active && pointer.x}
    <div class={['tip', { left: pointer.x > width / 2, up: pointer.y > height / 2 }]} style:left="{pointer.x}px" style:top="{pointer.y}px">
      <strong>{formatBytes(active.bytes)}</strong>
      <span>{nameOf(active)}</span>
      <small>{percent(active.bytes / total)}, {t('files', { n: formatNumber(active.files) })}</small>
    </div>
  {/if}
</div>

<style>
  .map { position: relative; height: clamp(320px, calc(100vh - 330px), 720px); }
  button {
    position: absolute; display: flex; flex-direction: column; align-items: flex-start; padding: 10px 12px; border: 0; border-radius: 4px;
    background: color-mix(in oklab, var(--accent) 34%, var(--surface)); color: var(--text); text-align: left; overflow: hidden; transition: background 0.12s;
  }
  .file { background: color-mix(in oklab, var(--accent2) 34%, var(--surface)); }
  .rest, .rest:disabled { background: color-mix(in oklab, var(--text) 14%, var(--surface)); color: var(--text); }
  .dir.hot { background: color-mix(in oklab, var(--accent) 52%, var(--surface)); }
  .file.hot { background: color-mix(in oklab, var(--accent2) 52%, var(--surface)); }
  button:focus-visible { outline-offset: -3px; outline-color: var(--text); }
  button strong { max-width: 100%; font-weight: 650; line-height: 1.2; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button span { font-size: 13px; opacity: 0.85; white-space: nowrap; }
  .tip { position: absolute; z-index: 2; display: grid; width: max-content; max-width: 280px; margin: 14px; padding: 10px 14px; border-radius: 10px; background: var(--text); color: var(--bg); pointer-events: none; box-shadow: 0 10px 28px rgb(0 0 0 / 0.35); }
  .tip.left { transform: translateX(calc(-100% - 28px)); }
  .tip.up { transform: translateY(calc(-100% - 28px)); }
  .tip.left.up { transform: translate(calc(-100% - 28px), calc(-100% - 28px)); }
  .tip strong { font-size: 18px; font-weight: 700; }
  .tip span { font-weight: 600; overflow-wrap: anywhere; }
  .tip small { opacity: 0.75; }
</style>
