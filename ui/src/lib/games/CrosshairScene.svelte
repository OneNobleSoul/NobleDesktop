<script lang="ts">
  // Simple places as the background of a crosshair. The middle stays calm.
  import type { Snippet } from 'svelte';
  import type { Scene } from './scenes';

  interface Props { scene: Scene; children?: Snippet }
  let { scene, children }: Props = $props();
</script>

<div class={['scene', scene]}>
  <svg viewBox="0 0 160 100" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
    {#if scene === 'corner'}
      <path d="M118 -60V72L240 110V-60z" fill="#1b2029" />
      <path d="M-80 78H118L240 116V220H-80z" fill="#12151b" />
      <path d="M-80 76H118L240 114V117L118 79H-80z" fill="#3a4250" />
      <path d="M8 77V36H36V77z" fill="#222834" />
    {:else if scene === 'wall'}
      <path d="M-80 -60H240V18H-80z" fill="#cdbfa6" />
      <path d="M-80 18H240V21H-80z" fill="#a8977a" />
      <path d="M96 21H240V81H132z" fill="#ece3d1" />
      <path d="M-80 81H240V180H-80z" fill="#a39073" />
      <path d="M-80 78H240V82H-80z" fill="#8b7859" />
    {:else if scene === 'field'}
      <path d="M-80 -60H240V16H-80z" fill="#a9d5ec" />
      <path d="M-80 20Q-20 2 40 15T150 9T240 20V40H-80z" fill="#3f7a45" />
      <path d="M-80 30Q20 18 90 26T240 22V60H-80z" fill="#5a9c48" />
      <path d="M-80 82Q20 68 100 80T240 74V200H-80z" fill="#4b8a3d" />
    {:else}
      <g fill="#fff">
        <path d="M14 30a8 8 0 0 1 9-8a11 11 0 0 1 20-2a8 8 0 0 1 9 10z" fill-opacity="0.85" />
        <path d="M108 78a7 7 0 0 1 8-7a10 10 0 0 1 18-3a9 9 0 0 1 11 10z" fill-opacity="0.7" />
        <path d="M118 18a5 5 0 0 1 6-5a8 8 0 0 1 14 0a5 5 0 0 1 6 5z" fill-opacity="0.55" />
      </g>
    {/if}
  </svg>
  {@render children?.()}
</div>

<style>
  .scene { position: absolute; inset: 0; overflow: hidden; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .corner { background: linear-gradient(90deg, #262c37, #2f3643); }
  .wall { background: #ddd1bb; }
  .field { background: #69ab52; }
  .sky { background: linear-gradient(#4a93d6, #9fcdf0); }
</style>
