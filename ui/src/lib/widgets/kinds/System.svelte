<script lang="ts">
  import BatteryCharging from '@lucide/svelte/icons/battery-charging';
  import BatteryMedium from '@lucide/svelte/icons/battery-medium';
  import { formatNumber, translator } from '../../state/i18n.svelte';
  import { text } from '../config';
  import { useStats } from '../data/sources';
  import { uptimeText } from '../data/time';
  import Hint from '../parts/Hint.svelte';
  import Meter from '../parts/Meter.svelte';
  import Ring from '../parts/Ring.svelte';
  import Spark from '../parts/Spark.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    cpu: ['Prozessor', 'Processor'],
    ram: ['Speicher', 'Memory'],
    battery: ['Akku', 'Battery'],
    used: ['{n} von {all} GB', '{n} of {all} GB'],
    up: ['Läuft seit {time}', 'Up for {time}'],
    failed: ['Keine Werte vom System.', 'No values from the system.'],
    retry: ['Noch einmal', 'Try again'],
  });
  const live = useStats();
  const now = $derived(live.value.now);
  const GB = 1024 ** 3;
  const percent = (part: number): number => Math.round(Math.max(0, Math.min(1, part)) * 100);
  const memory = $derived(now?.memTotal ? now.memUsed / now.memTotal : 0);
  const used = $derived(now ? t('used', { n: formatNumber(now.memUsed / GB, 1), all: formatNumber(now.memTotal / GB) }) : '');
</script>

{#if !now}
  <div class="empty">{#if live.status === 'error'}<Hint text={t('failed')} action={{ label: t('retry'), run: live.reload }} />{/if}</div>
{:else if text(widget, 'style') === 'rings'}
  <div class="rings">
    {#snippet ring(value: number, name: string, color: string)}
      <div class="one"><Ring {value} width={10} {color} label="{name} {percent(value)} %"><b>{percent(value)}</b></Ring><span>{name}</span></div>
    {/snippet}
    {@render ring(now.cpu, t('cpu'), 'var(--accent)')}
    {@render ring(memory, t('ram'), 'var(--accent2)')}
    {#if now.battery.present}{@render ring(now.battery.percent / 100, t('battery'), 'var(--text)')}{/if}
  </div>
{:else}
  <div class="system">
    <div class="graph"><Spark values={live.value.cpu} max={1} /></div>
    <section>
      <div>
        <h3>{t('cpu')}</h3>
        <p class="big">{percent(now.cpu)}<small>%</small></p>
      </div>
      <div class="ram">
        <h3>{t('ram')}</h3>
        <p class="big">{percent(memory)}<small>%</small></p>
        <p class="used">{used}</p>
      </div>
    </section>
    <footer>
      <Meter value={memory} label={t('ram')} color="var(--accent2)" />
      <p>
        <span>{t('up', { time: uptimeText(now.uptimeSec) })}</span>
        {#if now.battery.present}<span class="battery">{#if now.battery.charging}<BatteryCharging aria-hidden="true" />{:else}<BatteryMedium aria-hidden="true" />{/if}{Math.round(now.battery.percent)} %</span>{/if}
      </p>
    </footer>
  </div>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .system { position: absolute; inset: 0; display: flex; flex-direction: column; justify-content: space-between; padding: var(--pad); font-variant-numeric: tabular-nums; }
  .graph { position: absolute; inset: auto 0 0; height: 54%; }
  section { position: relative; display: flex; gap: 10cqw; }
  h3 { font-size: 13px; font-weight: 600; color: var(--muted); }
  .big { font: 640 clamp(30px, min(19cqw, 32cqh), 72px)/1 var(--font-display); letter-spacing: -0.045em; white-space: nowrap; }
  .big small { font-size: 0.45em; letter-spacing: 0; margin-left: 0.12em; color: var(--muted); }
  .used { font-size: 13px; color: var(--muted); white-space: nowrap; }
  footer { position: relative; display: none; gap: 8px; }
  footer p { display: flex; justify-content: space-between; gap: 12px; font-size: 13px; white-space: nowrap; }
  .battery { display: flex; align-items: center; gap: 5px; }
  .battery :global(svg) { width: 17px; height: 17px; }
  @container (min-height: 230px) {
    .graph { inset: auto 0 calc(var(--pad) + 42px); height: 42%; }
    footer { display: grid; }
  }
  @container (max-width: 210px) { .ram { display: none; } .big { font-size: min(34cqw, 42cqh); } }
  @container (max-height: 130px) { .used { display: none; } }
  @container (max-height: 95px) {
    .graph { height: 36%; }
    h3 { font-size: 12px; line-height: 1.2; }
    .big { font-size: 25px; }
  }

  .rings { position: absolute; inset: 0; display: flex; justify-content: space-evenly; align-items: center; gap: 4cqw; padding: var(--pad); }
  .one { flex: 0 1 min(30cqw, 100cqh - 2 * var(--pad) - 24px); min-width: 0; display: grid; gap: 8px; text-align: center; font-size: 13px; color: var(--muted); }
  .one span { overflow: hidden; text-overflow: ellipsis; }
  .one b { font: 650 32cqw/1 var(--font-display); letter-spacing: -0.04em; color: var(--text); font-variant-numeric: tabular-nums; }
  @container (max-height: 110px) { .one > span { display: none; } .one { flex-basis: min(30cqw, 100cqh - 2 * var(--pad)); } }
  @container (max-aspect-ratio: 1) {
    .rings { flex-wrap: wrap; }
    .one { flex-basis: min(40cqw, 36cqh); }
  }
</style>
