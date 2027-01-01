<script lang="ts">
  // Drawn stand-in for a widget. Miniatures show dozens of them, so there is no data and no timer behind it.
  import Puzzle from '@lucide/svelte/icons/puzzle';
  import { guestId } from '$lib/widgets/guests.svelte';
  import { sketchOf } from './sketch';

  interface Props { kind: string; w: number; h: number }
  let { kind, w, h }: Props = $props();
  const sketch = $derived(guestId(kind) === undefined ? sketchOf(kind) : 'own');
  const unit = $derived(Math.min(w, h * 1.9));
  const rows = $derived(Math.max(1, Math.min(6, Math.floor((h - 30) / 34))));
  const cells = $derived(Math.max(4, Math.min(12, Math.floor((w - 24) / 58) * Math.floor((h - 24) / 58))));
</script>

<div class={['widget', sketch]} style:--u="{unit}px" aria-hidden="true">
  {#if sketch === 'own'}
    <Puzzle />
  {:else if sketch === 'time'}
    <strong>14:07</strong>{#if h > 110}<i class="line short"></i>{/if}
  {:else if sketch === 'number'}
    <strong>24</strong><i class="line short"></i>
  {:else if sketch === 'dial'}
    <svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="44" /><path d="M50 50 38 27" /><path class="tint" d="M50 50 78 42" /></svg>
  {:else if sketch === 'month'}
    <i class="line title"></i>
    <div class="days">{#each { length: 35 }, i (i)}<i class={{ today: i === 17 }}></i>{/each}</div>
  {:else if sketch === 'weather'}
    <i class="sun"></i><strong>18°</strong>
  {:else if sketch === 'media'}
    <i class="cover"></i>
    <div class="lines"><i class="line title"></i><i class="line short"></i><i class="line track"></i></div>
  {:else if sketch === 'graph'}
    <i class="line title"></i>
    <svg class="graph" viewBox="0 0 100 40" preserveAspectRatio="none"><path class="area" d="M0 40V28l12-6 12 8 14-18 14 12 14-6 14-10 20 6v26z" /><path d="M0 28l12-6 12 8 14-18 14 12 14-6 14-10 20 6" /></svg>
  {:else if sketch === 'bars'}
    {#each { length: rows }, i (i)}<i class="bar" style:--v="{[72, 45, 86, 30, 60, 52][i]}%"></i>{/each}
  {:else if sketch === 'photo'}
    <svg viewBox="0 0 100 60" preserveAspectRatio="xMidYMid slice"><path class="hill" d="M0 60V44l26-22 20 18 16-10 38 26v4z" /><circle class="tint" cx="74" cy="16" r="7" /></svg>
  {:else if sketch === 'grid'}
    {#each { length: cells }, i (i)}<i class={['app', { alt: i % 3 === 1 }]}></i>{/each}
  {:else if sketch === 'moon'}
    <svg viewBox="0 0 100 100"><circle class="dark" cx="50" cy="50" r="36" /><path class="light" d="M50 14a36 36 0 0 1 0 72 26 36 0 0 0 0-72z" /></svg>
  {:else}
    <i class="line title"></i>
    {#each { length: rows }, i (i)}
      <div class="row">{#if sketch === 'list'}<i class="dot"></i>{/if}<i class="line" style:width="{[78, 56, 68, 44, 72, 60][i]}%"></i></div>
    {/each}
  {/if}
</div>

<style>
  .widget { display: flex; flex-direction: column; justify-content: center; gap: 12px; width: 100%; height: 100%; padding: 18px; color: var(--text); overflow: hidden; }
  i { display: block; flex: none; }
  strong { font: 700 calc(var(--u) * 0.27) / 1 var(--font-display); letter-spacing: -0.02em; }
  .time, .number, .own { align-items: center; }
  .own :global(svg) { width: calc(var(--u) * 0.3); height: auto; stroke: var(--accent); stroke-width: 1.5; }
  .weather { flex-direction: row; align-items: center; }
  .line { height: 9px; border-radius: 5px; background: rgb(var(--text-rgb) / 0.34); }
  .title { width: 42%; height: 11px; background: rgb(var(--text-rgb) / 0.75); }
  .short { width: 46%; }
  .track { width: 100%; background: linear-gradient(90deg, var(--accent) 40%, rgb(var(--text-rgb) / 0.2) 0); }
  .row { display: flex; align-items: center; gap: 12px; }
  .dot { width: 16px; height: 16px; border-radius: 6px; box-shadow: inset 0 0 0 3px var(--accent); }
  .list, .text { justify-content: flex-start; }
  .days { display: grid; grid-template-columns: repeat(7, 1fr); gap: 7px; flex: 1; }
  .days i { border-radius: 5px; background: rgb(var(--text-rgb) / 0.16); }
  .days .today { background: var(--accent); }
  .sun { width: calc(var(--u) * 0.24); aspect-ratio: 1; border-radius: 50%; background: var(--accent2); }
  .media { flex-direction: row; align-items: center; gap: 18px; }
  .cover { height: min(100%, 120px); aspect-ratio: 1; border-radius: 14px; background: linear-gradient(135deg, var(--accent), var(--accent2)); }
  .lines { display: grid; gap: 12px; flex: 1; }
  .bar { width: 100%; height: 12px; border-radius: 6px; background: linear-gradient(90deg, var(--accent) var(--v), rgb(var(--text-rgb) / 0.16) 0); }
  .photo { padding: 0; }
  .grid { flex-flow: row wrap; align-content: center; gap: 12px; }
  .app { width: 46px; height: 46px; border-radius: 13px; background: var(--accent); }
  .app.alt { background: var(--accent2); }
  svg { width: 100%; height: 100%; min-height: 0; fill: none; stroke: var(--text); stroke-width: 5; stroke-linecap: round; }
  .dial circle { stroke: rgb(var(--text-rgb) / 0.4); stroke-width: 3; }
  svg .tint { stroke: var(--accent); }
  .graph { flex: 1; stroke: var(--accent); stroke-width: 2; }
  .graph path { vector-effect: non-scaling-stroke; stroke-width: 5; }
  .area, .graph .area { fill: rgb(var(--accent-rgb) / 0.25); stroke: none; }
  .photo svg { stroke: none; background: rgb(var(--accent2-rgb) / 0.35); }
  .hill { fill: rgb(var(--accent-rgb) / 0.7); }
  .photo .tint { fill: var(--text); }
  .dark { fill: rgb(var(--text-rgb) / 0.18); stroke: none; }
  .light { fill: var(--text); stroke: none; }
</style>
