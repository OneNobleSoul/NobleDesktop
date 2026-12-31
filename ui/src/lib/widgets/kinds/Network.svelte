<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Check from '@lucide/svelte/icons/check';
  import Copy from '@lucide/svelte/icons/copy';
  import Shield from '@lucide/svelte/icons/shield-check';
  import { attempt } from '../../components/toast.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { flag, text } from '../config';
  import { rate, scaleMax } from '../data/rates';
  import { useStats } from '../data/sources';
  import Hint from '../parts/Hint.svelte';
  import Spark from '../parts/Spark.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    down: ['Empfangen', 'Receiving'],
    up: ['Senden', 'Sending'],
    copy: ['{ip} kopieren', 'Copy {ip}'],
    copied: ['Kopiert', 'Copied'],
    vpn: ['VPN', 'VPN'],
    offline: ['Keine Verbindung', 'No connection'],
    failed: ['Keine Werte vom Netzwerk.', 'No values from the network.'],
    retry: ['Noch einmal', 'Try again'],
  });
  const live = useStats();
  const now = $derived(live.value.now);
  const unit = $derived(text(widget, 'unit') === 'bits' ? 'bits' : 'bytes');
  const down = $derived(rate(now?.netDown ?? 0, unit));
  const up = $derived(rate(now?.netUp ?? 0, unit));
  /** One scale for both directions, so their sizes can be compared. */
  const max = $derived(scaleMax([...live.value.down, ...live.value.up], 128 * 1024));

  let copied = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;
  async function copy(ip: string): Promise<void> {
    await attempt(async () => {
      await navigator.clipboard.writeText(ip);
      copied = ip;
      clearTimeout(timer);
      timer = setTimeout(() => (copied = ''), 1600);
    });
  }
  $effect(() => () => clearTimeout(timer));
</script>

{#if !now}
  <div class="empty">{#if live.status === 'error'}<Hint text={t('failed')} action={{ label: t('retry'), run: live.reload }} />{/if}</div>
{:else}
  <div class="network">
    <section>
      <p title={t('down')}><ArrowDown aria-label={t('down')} /><b>{down.value}</b><small>{down.unit}</small></p>
      <p class="up" title={t('up')}><ArrowUp aria-label={t('up')} /><b>{up.value}</b><small>{up.unit}</small></p>
    </section>
    <div class="graph">
      <div><Spark values={live.value.down} {max} /></div>
      <div><Spark values={live.value.up} {max} color="var(--accent2)" flip /></div>
    </div>
    {#if flag(widget, 'addresses')}
      <ul>
        {#each now.addresses as a (a.adapter + a.ip)}
          <li>
            <button type="button" aria-label={t('copy', { ip: a.ip })} title={t('copy', { ip: a.ip })} onclick={() => copy(a.ip)}>
              <span class="adapter">{a.adapter}</span>
              {#if a.vpn}<span class="vpn"><Shield aria-hidden="true" />{t('vpn')}</span>{/if}
              <span class="ip">{copied === a.ip ? t('copied') : a.ip}</span>
              {#if copied === a.ip}<Check aria-hidden="true" />{:else}<Copy aria-hidden="true" />{/if}
            </button>
          </li>
        {:else}
          <li class="offline">{t('offline')}</li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .network { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 10px; padding: var(--pad); font-variant-numeric: tabular-nums; }
  section { flex: none; display: flex; justify-content: space-between; gap: 12px; }
  p { display: flex; align-items: baseline; gap: 4px; white-space: nowrap; }
  p :global(svg) { align-self: center; width: clamp(15px, 6cqw, 22px); height: clamp(15px, 6cqw, 22px); stroke-width: 2.6; color: var(--accent); }
  .up :global(svg) { color: var(--accent2); }
  p b { font: 640 clamp(20px, 10.5cqw, 44px)/1 var(--font-display); letter-spacing: -0.04em; }
  p small { font-size: 12.5px; color: var(--muted); }
  .graph { flex: 1; min-height: 0; display: grid; grid-template-rows: 1.5fr 1fr; gap: 2px; margin-inline: calc(var(--pad) * -1); }
  .graph > div { min-height: 0; }
  ul { flex: none; margin: 0 -8px -6px; padding: 0; list-style: none; max-height: 45%; overflow-y: auto; }
  button { display: flex; align-items: center; gap: 8px; width: 100%; height: 28px; padding: 0 8px; border: 0; border-radius: 8px; background: none; }
  button:hover { background: var(--hover); }
  .adapter { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--muted); }
  .ip { margin-left: auto; font-weight: 600; }
  .vpn { display: flex; align-items: center; gap: 3px; color: var(--accent); font-size: 12.5px; font-weight: 650; }
  .vpn :global(svg) { width: 14px; height: 14px; }
  button > :global(svg) { flex: none; width: 13px; height: 13px; color: var(--muted); }
  .offline { padding: 4px 8px; color: var(--muted); }
  @container (max-height: 170px) { ul { display: none; } }
  @container (max-width: 230px) {
    p { display: grid; grid-template-columns: auto auto; gap: 0 4px; }
    p small { grid-column: 2; font-size: 11px; line-height: 1.2; }
  }
</style>
