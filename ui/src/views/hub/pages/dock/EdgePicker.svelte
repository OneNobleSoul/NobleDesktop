<script lang="ts">
  // The four screen edges, picked on a small drawing of the screen.
  import { local } from '$lib/state/i18n.svelte';
  import type { DockEdge } from '$lib/types';
  import { edgeNames } from '../../names';

  interface Props { value: DockEdge; label: string; onchange: (edge: DockEdge) => void }
  let { value, label, onchange }: Props = $props();
  const edges: DockEdge[] = ['top', 'left', 'right', 'bottom'];
</script>

<div class="screen" role="radiogroup" aria-label={label}>
  {#each edges as edge (edge)}
    <button type="button" role="radio" aria-checked={value === edge} aria-label={local(edgeNames[edge])} title={local(edgeNames[edge])} class={edge} onclick={() => onchange(edge)}><i></i></button>
  {/each}
  <span aria-hidden="true">{local(edgeNames[value])}</span>
</div>

<style>
  .screen { position: relative; display: grid; place-items: center; width: 208px; height: 124px; border-radius: 14px; background: rgb(var(--bg-rgb) / 0.6); box-shadow: inset 0 0 0 2px var(--line); font-weight: 650; }
  button { position: absolute; display: grid; place-items: center; padding: 0; border: 0; border-radius: 10px; background: transparent; }
  i { border-radius: 4px; background: rgb(var(--text-rgb) / 0.22); transition: background 0.15s; }
  .top, .bottom { left: 38px; right: 38px; height: 28px; }
  .left, .right { top: 26px; bottom: 26px; width: 28px; }
  .top { top: 2px; } .bottom { bottom: 2px; } .left { left: 2px; } .right { right: 2px; }
  .top i, .bottom i { width: 78px; height: 9px; }
  .left i, .right i { width: 9px; height: 48px; }
  button:hover i { background: rgb(var(--text-rgb) / 0.45); }
  button[aria-checked='true'] i { background: var(--accent); }
</style>
