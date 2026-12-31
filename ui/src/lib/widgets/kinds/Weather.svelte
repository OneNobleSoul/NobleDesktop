<script lang="ts">
  import CloudSun from '@lucide/svelte/icons/cloud-sun';
  import WifiOff from '@lucide/svelte/icons/wifi-off';
  import { app, patch } from '../../state/app.svelte';
  import { formatDate, formatNumber, local, translator } from '../../state/i18n.svelte';
  import { flag } from '../config';
  import { isPreview } from '../context';
  import { hasPlace, useWeather } from '../data/forecast.svelte';
  import { useMinutes } from '../data/now.svelte';
  import Hint from '../parts/Hint.svelte';
  import PlaceSearch from '../parts/PlaceSearch.svelte';
  import WeatherIcon from '../parts/WeatherIcon.svelte';
  import type { WidgetProps } from '../registry';
  import { conditionName, inUnit, upcoming } from '../weather';

  let { widget }: WidgetProps = $props();
  const t = translator({
    off: ['Das Wetter kommt von Open-Meteo. Dafür wird dein Ort an den Dienst geschickt.', 'The weather comes from Open-Meteo. Your place is sent to that service.'],
    on: ['Wetter einschalten', 'Turn weather on'],
    where: ['Wo bist du?', 'Where are you?'],
    failed: ['Das Wetter ist gerade nicht erreichbar.', 'The weather cannot be reached right now.'],
    retry: ['Noch einmal versuchen', 'Try again'],
    loading: ['Wetter wird geladen', 'Loading the weather'],
    feels: ['gefühlt {n}°', 'feels like {n}°'],
    wind: ['Wind {n} km/h', 'Wind {n} km/h'],
    now: ['Jetzt', 'Now'],
    today: ['Heute', 'Today'],
    stale: ['Stand {time}', 'As of {time}'],
    rain: ['Regenrisiko {n} %', 'Chance of rain {n}%'],
  });

  const preview = isPreview();
  const live = useWeather();
  const minute = useMinutes();
  const settings = $derived(app.settings.weather);
  const weather = $derived(live.value);
  const degrees = (celsius: number): string => `${formatNumber(inUnit(celsius, preview ? 'celsius' : settings.unit)).replace('-', '−')}°`;
  /** Local time of the place, whatever the time zone of the PC. */
  const there = (ms: number, options: Intl.DateTimeFormatOptions): string => formatDate(ms + (weather?.utcOffsetMs ?? 0), { ...options, timeZone: preview ? undefined : 'UTC' });

  const hours = $derived(weather ? upcoming(weather, minute.ms, 12) : []);
  const days = $derived.by(() => {
    const list = weather?.days ?? [];
    const low = Math.min(...list.map((d) => d.min));
    const span = Math.max(1, Math.max(...list.map((d) => d.max)) - low);
    return list.map((d, i) => ({
      ...d, name: i ? there(d.at, { weekday: 'short' }) : t('today'),
      left: ((d.min - low) / span) * 100, width: Math.max(6, ((d.max - d.min) / span) * 100),
    }));
  });
  const stale = $derived(weather && live.error && minute.ms - weather.fetchedAt > 3600_000 ? t('stale', { time: formatDate(weather.fetchedAt, { hour: '2-digit', minute: '2-digit' }) }) : '');
</script>

{#if !preview && !settings.enabled}
  <div class="center"><Hint icon={CloudSun} text={t('off')} action={{ label: t('on'), run: () => patch({ weather: { enabled: true } }) }} /></div>
{:else if !preview && !hasPlace()}
  <div class="setup"><h3>{t('where')}</h3><PlaceSearch /></div>
{:else if !weather}
  <div class="center">
    {#if live.status === 'error'}
      <Hint icon={WifiOff} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
    {:else}
      <div class="ghost" role="status" aria-label={t('loading')}><i></i><i></i><i></i></div>
    {/if}
  </div>
{:else}
  <div class={['weather', { hourly: flag(widget, 'hours'), daily: flag(widget, 'days') }]}>
    <section class="now">
      <div class="figures">
        <p class="place">{preview ? 'Bremen' : settings.label}{#if stale}<small>{stale}</small>{/if}</p>
        <p class="temp">{degrees(weather.now.temp)}</p>
        <p class="sky"><b>{local(conditionName(weather.now.code))}</b> <span>{t('feels', { n: degrees(weather.now.feels).slice(0, -1) })}</span></p>
      </div>
      <div class="icon"><WeatherIcon code={weather.now.code} day={weather.now.day} /></div>
    </section>
    {#if flag(widget, 'hours')}
      <ol class="hours">
        {#each hours as h, i (h.at)}
          <li>
            <span>{i ? there(h.at, { hour: '2-digit' }).replace(/ .*/, '') : t('now')}</span>
            <i><WeatherIcon code={h.code} day={h.day} label={local(conditionName(h.code))} /></i>
            <b>{degrees(h.temp)}</b>
          </li>
        {/each}
      </ol>
    {/if}
    {#if flag(widget, 'days')}
      <ol class="days">
        {#each days as d (d.at)}
          <li title={d.rain ? t('rain', { n: d.rain }) : undefined}>
            <span>{d.name}</span>
            <i><WeatherIcon code={d.code} label={local(conditionName(d.code))} /></i>
            <span class="low">{degrees(d.min)}</span>
            <span class="range"><em style:left="{d.left}%" style:width="{d.width}%"></em></span>
            <b>{degrees(d.max)}</b>
          </li>
        {/each}
      </ol>
    {/if}
  </div>
{/if}

<style>
  .center, .setup { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .setup { flex-direction: column; gap: 10px; }
  h3 { font: 650 17px/1.2 var(--font-display); }
  .ghost { margin: auto 0; display: grid; gap: 12px; width: 100%; }
  .ghost i { height: 14px; border-radius: 7px; background: var(--quiet); animation: breathe 1.6s ease-in-out infinite alternate; }
  .ghost i:first-child { width: 40%; height: 44px; border-radius: 12px; }
  .ghost i:last-child { width: 70%; }
  @keyframes breathe { to { opacity: 0.45; } }

  .weather { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 14px; padding: var(--pad); font-variant-numeric: tabular-nums; }
  .now { flex: 1; min-height: 0; display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .weather.hourly .now, .weather.daily .now { flex: none; }
  .figures { min-width: 0; }
  .place { font-weight: 650; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .place small { margin-left: 8px; font-weight: 400; font-size: 12px; color: var(--muted); }
  .temp { font: 640 clamp(40px, min(24cqw, 46cqh), 88px)/0.95 var(--font-display); letter-spacing: -0.05em; margin-left: -0.03em; }
  .hourly .temp, .daily .temp { font-size: clamp(38px, min(21cqw, 26cqh), 76px); }
  .sky { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-size: 13px; color: var(--muted); }
  .sky b { color: var(--text); font-weight: 600; }
  .icon { flex: none; width: min(36cqw, 62cqh, 132px); aspect-ratio: 1; margin: -4px; }
  .hourly .icon, .daily .icon { width: min(32cqw, 40cqh, 112px); }

  ol { margin: 0; padding: 0; list-style: none; overflow: hidden; }
  li i { font-style: normal; }
  /* Entries that do not fit wrap out of sight, the others share the room. */
  .hours { flex: none; display: flex; flex-flow: row wrap; height: 66px; margin-inline: -8px; }
  .hours li { flex: 1 0 42px; height: 66px; display: grid; justify-items: center; align-content: space-between; }
  .hours span { font-size: 12px; color: var(--muted); }
  .hours i { width: 26px; height: 26px; }
  .hours b { font-weight: 600; font-size: 13px; }
  .days { flex: 1; min-height: 0; display: flex; flex-flow: column wrap; }
  .days li { flex: 1 0 27px; max-height: 40px; width: 100%; display: grid; grid-template-columns: 3.2em 24px 2.2em 1fr 2.2em; align-items: center; gap: 8px; }
  .days i { width: 24px; height: 24px; }
  .days b { font-weight: 600; text-align: right; }
  .low { color: var(--muted); text-align: right; }
  .range { position: relative; height: 5px; border-radius: 3px; background: var(--quiet); }
  .range em { position: absolute; inset-block: 0; border-radius: 3px; background: linear-gradient(to right, var(--accent2), var(--accent)); }

  @container (max-height: 215px) {
    .weather { gap: 10px; }
    .weather.daily.hourly .days { display: none; }
  }
  @container (max-height: 192px) {
    .hours, .days { display: none; }
    .weather.weather .now { flex: 1; }
    .weather .temp { font-size: clamp(34px, min(24cqw, 42cqh), 72px); }
    .weather .icon { width: min(36cqw, 62cqh); }
  }
  /* Low and wide: the hours move beside the current weather. */
  @container (min-width: 400px) and (max-height: 215px) {
    .weather.hourly { flex-direction: row; align-items: center; gap: 20px; }
    .weather.hourly .now { flex: none; max-width: 46cqw; }
    .weather.hourly .icon { width: min(40cqh, 84px); }
    .weather.hourly .hours { display: flex; flex: 1; margin: 0; height: 76px; }
    .weather.hourly .hours li { height: 76px; }
    .weather.hourly .hours i { width: 32px; height: 32px; }
  }
  @container (max-width: 190px) {
    .sky span { display: none; }
    .hourly .icon, .daily .icon { width: 38cqw; }
  }
  @container (max-width: 150px) and (max-height: 130px) { .sky { display: none; } }
</style>
