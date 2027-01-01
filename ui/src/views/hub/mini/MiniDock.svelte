<script lang="ts">
  import type { DockStyle, Material } from '$lib/types';
  import { miniMaterial } from './material';

  interface Props { dock: DockStyle; material: Material; apps: number }
  let { dock, material, apps }: Props = $props();
  const side = $derived(dock.edge === 'left' || dock.edge === 'right');
  const skin = $derived(miniMaterial[material]);
</script>

<div class={['dock', dock.edge, { side }]} style:--i="{dock.iconSize}px" style:background={skin.background} style:box-shadow={skin.shadow}>
  {#each { length: Math.min(9, Math.max(5, apps)) }, i (i)}<i class={['app', `c${i % 4}`]}></i>{/each}
  {#if dock.showClock}<b class={{ side }}>14:07</b>{/if}
</div>

<style>
  .dock {
    position: absolute; display: flex; align-items: center; gap: calc(var(--i) * 0.2);
    padding: calc(var(--i) * 0.2); border-radius: min(var(--radius), calc(var(--i) * 0.55)); color: var(--text);
  }
  .side { flex-direction: column; }
  .bottom { left: 50%; bottom: 8px; translate: -50% 0; }
  .top { left: 50%; top: 8px; translate: -50% 0; }
  .left { left: 8px; top: 50%; translate: 0 -50%; }
  .right { right: 8px; top: 50%; translate: 0 -50%; }
  .app { width: var(--i); height: var(--i); border-radius: 26%; background: var(--accent); }
  .c1 { background: color-mix(in srgb, var(--accent2) 85%, var(--text)); }
  .c2 { background: color-mix(in srgb, var(--text) 74%, var(--surface)); }
  .c3 { background: color-mix(in srgb, var(--accent) 45%, var(--accent2)); }
  b { padding: 0 calc(var(--i) * 0.16); font: 650 calc(var(--i) * 0.42) / 1 var(--font); }
  b.side { font-size: calc(var(--i) * 0.36); padding: calc(var(--i) * 0.1) 0; }
</style>
