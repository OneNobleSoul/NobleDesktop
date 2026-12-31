<script lang="ts">
  import Battery from '@lucide/svelte/icons/battery-medium';
  import BatteryCharging from '@lucide/svelte/icons/battery-charging';
  import { app } from '$lib/state/app.svelte';
  import { formatDate, formatNumber, local, translator } from '$lib/state/i18n.svelte';
  import { useWeather } from '$lib/widgets/data/forecast.svelte';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import { useStats } from '$lib/widgets/data/sources';
  import WeatherIcon from '$lib/widgets/parts/WeatherIcon.svelte';
  import { conditionName, inUnit } from '$lib/widgets/weather';
  import PowerMenu from './PowerMenu.svelte';

  let { hide }: { hide: () => void } = $props();
  const t = translator({ percent: ['{n} %', '{n}%'], battery: ['Akku {n} %', 'Battery {n}%'], charging: ['Akku {n} %, lädt', 'Battery {n}%, charging'] });

  const now = useMinutes();
  const forecast = useWeather();
  const weather = $derived(forecast.value?.now);
  const degrees = $derived(weather && `${formatNumber(inUnit(weather.temp, app.settings.weather.unit)).replace('-', '−')}°`);
  const stats = useStats();
  const battery = $derived(stats.value.now?.battery);
  const batteryText = $derived(battery && t(battery.charging ? 'charging' : 'battery', { n: Math.round(battery.percent) }));
</script>

<header>
  <time datetime={new Date(now.ms).toISOString()}>
    <b>{formatDate(now.ms, { hour: '2-digit', minute: '2-digit' })}</b>
    {formatDate(now.ms, { weekday: 'long', day: 'numeric', month: 'long' })}
  </time>
  <PowerMenu {hide} />
  {#if weather || battery?.present}
    <p>
      {#if weather}
        <span class="weather"><WeatherIcon code={weather.code} day={weather.day} />{degrees} {local(conditionName(weather.code))}</span>
      {/if}
      {#if battery?.present}
        <span title={batteryText} role="img" aria-label={batteryText}>{#if battery.charging}<BatteryCharging />{:else}<Battery />{/if}{t('percent', { n: Math.round(battery.percent) })}</span>
      {/if}
    </p>
  {/if}
</header>

<style>
  header { flex: none; display: grid; grid-template-columns: minmax(0, 1fr) auto; column-gap: 12px; padding: 16px 14px 0 20px; }
  time { font-size: 14px; color: var(--muted); }
  b { display: block; font: 650 40px/1 var(--font-display); font-variant-numeric: tabular-nums; letter-spacing: -0.01em; color: var(--text); margin-bottom: 6px; }
  p { grid-column: 1 / -1; display: flex; gap: 16px; margin-top: 8px; font-size: 13.5px; font-weight: 550; }
  span { display: flex; align-items: center; gap: 6px; }
  span > :global(svg) { width: 20px; height: 20px; }
  .weather > :global(svg) { width: 24px; height: 24px; }
</style>
