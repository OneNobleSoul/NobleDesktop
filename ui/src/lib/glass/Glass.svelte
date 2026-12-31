<script lang="ts">
  // Surface in the material of the current look. Used by widgets, dock and flyouts.
  import type { Snippet } from 'svelte';
  import type { Material } from '../types';
  import { app } from '../state/app.svelte';

  interface Props { material?: Material; radius?: number; class?: string; children: Snippet }
  let { material, radius, class: extra = '', children }: Props = $props();
  const m = $derived(material ?? app.settings.appearance.surface.material);
</script>

<div class={['glass', m, extra]} style:border-radius={radius === undefined ? 'var(--radius)' : `${radius}px`}>
  {@render children()}
</div>

<style>
  .glass { position: relative; overflow: hidden; background: rgb(var(--surface-rgb) / var(--surface-opacity)); }
</style>
