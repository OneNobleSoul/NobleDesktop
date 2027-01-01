<script lang="ts">
  import HardDrive from '@lucide/svelte/icons/hard-drive';
  import { formatBytes, translator } from '../../state/i18n.svelte';
  import { text } from '../config';
  import { useStats } from '../data/sources';
  import Hint from '../parts/Hint.svelte';
  import Meter from '../parts/Meter.svelte';
  import Ring from '../parts/Ring.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    free: ['{n} frei', '{n} free'],
    full: ['Fast voll, {n} frei', 'Almost full, {n} free'],
    used: ['{mount} {n} % belegt', '{mount} {n}% used'],
    failed: ['Keine Laufwerke gefunden.', 'No drives found.'],
    retry: ['Noch einmal', 'Try again'],
  });
  const FULL = 0.9;
  const live = useStats();
  const disks = $derived((live.value.now?.disks ?? []).filter((d) => d.total > 0).map((d) => ({ ...d, part: d.used / d.total, letter: d.mount.replace(/[:\\/]+$/, '') || d.mount })));
</script>

{#if !disks.length}
  <div class="empty">{#if live.status !== 'loading'}<Hint icon={HardDrive} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />{/if}</div>
{:else if text(widget, 'style') === 'rings'}
  <div class="rings">
    {#each disks as d (d.mount)}
      <div class="one">
        <Ring value={d.part} width={10} label={t('used', { mount: d.mount, n: Math.round(d.part * 100) })}><b>{d.letter}</b></Ring>
        <span>{t('free', { n: formatBytes(d.total - d.used) })}</span>
      </div>
    {/each}
  </div>
{:else}
  <ul>
    {#each disks as d (d.mount)}
      <li>
        <b class="letter">{d.letter}</b>
        <div>
          <p><span>{d.label}</span><strong>{t(d.part > FULL ? 'full' : 'free', { n: formatBytes(d.total - d.used) })}</strong></p>
          <Meter value={d.part} label={t('used', { mount: d.mount, n: Math.round(d.part * 100) })} height={10} />
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  ul { position: absolute; inset: 0; margin: 0; padding: calc(var(--pad) * 0.8) var(--pad); list-style: none; display: grid; grid-auto-rows: minmax(46px, 1fr); overflow-y: auto; }
  li { display: flex; align-items: center; gap: 16px; }
  .letter { flex: none; min-width: 0.75em; font: 680 clamp(28px, 13cqw, 48px)/1 var(--font-display); letter-spacing: -0.03em; }
  li > div { flex: 1; min-width: 0; display: grid; gap: 7px; }
  p { display: flex; justify-content: space-between; gap: 10px; white-space: nowrap; font-size: 13.5px; }
  p span { min-width: 0; overflow: hidden; text-overflow: ellipsis; color: var(--muted); }
  strong { font-weight: 600; font-variant-numeric: tabular-nums; }
  @container (max-width: 220px) { p span { display: none; } }

  .rings { position: absolute; inset: 0; display: flex; justify-content: space-evenly; align-items: center; gap: 4cqw; padding: var(--pad); }
  .one { flex: 0 1 min(34cqw, 100cqh - 2 * var(--pad) - 24px); min-width: 0; display: grid; gap: 8px; text-align: center; font-size: 13px; color: var(--muted); white-space: nowrap; }
  .one b { font: 680 38cqw/1 var(--font-display); color: var(--text); }
</style>
