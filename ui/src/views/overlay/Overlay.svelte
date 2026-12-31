<script lang="ts">
  // Transparent window above everything, one per monitor. The companion lives on the first one.
  import Toaster from '$lib/components/Toaster.svelte';
  import { on } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import CompanionLayer from './CompanionLayer.svelte';
  import EffectLayer from './EffectLayer.svelte';

  const monitor = Number(new URLSearchParams(location.search).get('monitor') ?? 0) || 0;
  let paused = $state(false);
  $effect(() => on('visuals:paused', (value) => (paused = value)));

  const effects = $derived(enabled('effects') && (app.settings.appearance.effects.kind !== 'none' || app.settings.appearance.effects.followWeather));
</script>

<div class="overlay">
  {#if effects}<EffectLayer {paused} />{/if}
  {#if monitor === 0}
    <CompanionLayer {paused} />
    <Toaster />
  {/if}
</div>

<style>
  .overlay { position: fixed; inset: 0; overflow: hidden; pointer-events: none; }
</style>
