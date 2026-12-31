<script lang="ts">
  import { EffectRenderer } from '$lib/effects';
  import { on } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import type { Effects } from '$lib/types';
  import { condition, getForecast, type Weather } from '$lib/widgets/weather';
  import { weatherEffect } from './weather-effect';

  interface Props { paused: boolean }
  let { paused }: Props = $props();

  const REFRESH_MS = 30 * 60_000;
  let canvas = $state<HTMLCanvasElement>();
  let renderer = $state.raw<EffectRenderer>();
  let sky = $state.raw<Weather['now']>();

  const base = $derived(app.settings.appearance.effects);
  const place = $derived(app.settings.weather);
  const follows = $derived(base.followWeather && place.enabled);
  const shown = $derived<Pick<Effects, 'kind' | 'intensity' | 'wind'>>(follows && sky ? weatherEffect(base, condition(sky.code), sky.wind) : base);

  $effect(() => {
    if (!follows || paused) return;
    const { lat, lon } = place;
    // Without a connection the look keeps its own effect. The next try follows by itself.
    const load = () => void getForecast(lat, lon).then((w) => (sky = w.now), () => {});
    load();
    const timer = setInterval(load, REFRESH_MS);
    const off = on('weather', load);
    return () => {
      clearInterval(timer);
      off();
    };
  });

  $effect(() => {
    if (!canvas) return;
    const r = new EffectRenderer(canvas, { kind: 'none', intensity: 0, wind: 0, color: '#ffffff' });
    renderer = r;
    return () => {
      renderer = undefined;
      r.destroy();
    };
  });
  $effect(() => renderer?.update({ kind: shown.kind, intensity: shown.intensity, wind: shown.wind, color: app.settings.appearance.palette.accent }));
  $effect(() => renderer?.setPaused(paused));
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
</style>
