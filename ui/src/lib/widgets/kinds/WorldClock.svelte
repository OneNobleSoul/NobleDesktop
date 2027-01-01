<script lang="ts">
  import Globe from '@lucide/svelte/icons/globe';
  import { translator } from '../../state/i18n.svelte';
  import { flag, text } from '../config';
  import { useMinutes } from '../data/now.svelte';
  import { timeParts } from '../data/time';
  import { offsetText, zoneCity, zoneTime } from '../data/zones';
  import Dial from '../parts/Dial.svelte';
  import Hint from '../parts/Hint.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    empty: ['Wähle in den Einstellungen des Widgets bis zu vier Orte.', 'Choose up to four places in the options of the widget.'],
    yesterday: ['gestern', 'yesterday'],
    today: ['heute', 'today'],
    tomorrow: ['morgen', 'tomorrow'],
    offset: ['{n} Std.', '{n} h'],
  });
  const minute = useMinutes();
  const hour12 = $derived(flag(widget, 'hour12'));
  const dials = $derived(text(widget, 'style') === 'dials');

  const places = $derived.by(() => {
    const now = new Date(minute.ms);
    return ['zone1', 'zone2', 'zone3', 'zone4'].flatMap((key) => {
      const zone = text(widget, key);
      const time = zoneTime(zone, now);
      if (!time) return [];
      const parts = timeParts(time.hours, time.minutes, 0, hour12);
      const day = time.dayShift < 0 ? t('yesterday') : time.dayShift > 0 ? t('tomorrow') : t('today');
      const offset = offsetText(time.offset);
      return [{
        key, city: zoneCity(zone), time, parts, night: time.hours < 6 || time.hours >= 20,
        note: [day, offset && t('offset', { n: offset })].filter(Boolean).join(', '),
      }];
    });
  });
</script>

{#if !places.length}
  <div class="empty"><Hint icon={Globe} text={t('empty')} /></div>
{:else if dials}
  <div class="dials">
    {#each places as p (p.key)}
      <figure class={{ night: p.night }}>
        <div><Dial hours={p.time.hours} minutes={p.time.minutes} marks="dots" disc label="{p.city} {p.parts.hours}:{p.parts.minutes}" /></div>
        <figcaption><b>{p.city}</b><span>{p.note}</span></figcaption>
      </figure>
    {/each}
  </div>
{:else}
  <ul style:--n={places.length}>
    {#each places as p (p.key)}
      <li>
        <div class="where"><b>{p.city}</b><span>{p.note}</span></div>
        <i class={['sky', { night: p.night }]} aria-hidden="true"></i>
        <time>{p.parts.hours}:{p.parts.minutes}{#if p.parts.suffix}<small>{p.parts.suffix}</small>{/if}</time>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  ul { position: absolute; inset: 0; margin: 0; padding: calc(var(--pad) * 0.7) var(--pad); list-style: none; display: grid; grid-template-columns: minmax(0, 1fr); grid-auto-rows: 1fr; }
  li { display: flex; align-items: center; gap: 10px; min-height: 0; }
  .where { flex: 1; min-width: 0; display: grid; line-height: 1.25; }
  .where b { font-weight: 650; font-size: clamp(13px, 20cqh / var(--n), 20px); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .where span { color: var(--muted); font-size: clamp(11px, 16cqh / var(--n), 14px); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sky { width: 9px; height: 9px; border-radius: 50%; background: var(--accent); }
  .sky.night { background: none; box-shadow: inset 2.5px -1px 0 0 var(--muted); }
  time { font: 600 min(56cqh / var(--n), 13cqw, 64px)/1 var(--font-display); letter-spacing: -0.03em; font-variant-numeric: tabular-nums; white-space: nowrap; }
  small { font-size: 0.38em; letter-spacing: 0; margin-left: 0.25em; color: var(--muted); }

  .dials { position: absolute; inset: 0; padding: var(--pad); display: flex; justify-content: space-around; gap: 14px; }
  figure { flex: 1 1 0; min-width: 0; margin: 0; display: flex; flex-direction: column; align-items: center; gap: 8px; }
  figure > div { flex: 1; min-height: 0; width: 100%; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); overflow: hidden; }
  .night { --surface-rgb: var(--bg-rgb); }
  figcaption { flex: none; display: grid; grid-template-columns: minmax(0, 1fr); text-align: center; line-height: 1.25; max-width: 100%; }
  figcaption b, figcaption span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  figcaption span { font-size: 12px; color: var(--muted); }
  @container (max-height: 130px) { .where span, figcaption span { display: none; } }
  @container (max-width: 230px) {
    .sky { display: none; }
    time { font-size: min(56cqh / var(--n), 11cqw); }
    .where b { font-size: 13px; }
  }
</style>
