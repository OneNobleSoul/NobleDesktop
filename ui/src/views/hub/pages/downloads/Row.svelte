<script lang="ts">
  import Film from '@lucide/svelte/icons/film';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Music from '@lucide/svelte/icons/music';
  import Play from '@lucide/svelte/icons/play';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, translator } from '$lib/state/i18n.svelte';
  import type { Download } from '$lib/types';
  import { fileName } from '../../util/files';
  import { percent } from '../../util/format';
  import { qualityName, remaining } from './format';
  import { problemText } from './problems';
  import { retry } from './state.svelte';

  let { item }: { item: Download } = $props();

  const t = translator({
    waiting: ['Kommt gleich dran', 'Up next'], running: ['Wird geladen', 'Downloading'], converting: ['Wird fertiggestellt', 'Finishing'], done: ['Fertig', 'Done'],
    cancelled: ['Abgebrochen', 'Cancelled'], failed: ['Hat nicht geklappt', 'Did not work'], interrupted: ['Unterbrochen', 'Interrupted'],
    kept: ['Das Original liegt trotzdem im Ordner.', 'The original is in the folder nevertheless.'],
    cancel: ['{title} abbrechen', 'Cancel {title}'], open: ['Öffnen', 'Open'], reveal: ['Im Ordner zeigen', 'Show in folder'], retry: ['Nochmal versuchen', 'Try again'],
    speed: ['{speed} pro Sekunde', '{speed} per second'],
  });

  const active = $derived(['waiting', 'running', 'converting'].includes(item.state));
  /** Nobody knows how long putting picture and sound together takes. */
  const known = $derived(item.state === 'running' || item.progress > 0);
</script>

<li class={item.state}>
  <span class="kind" aria-hidden="true">{#if item.quality === 'audio'}<Music />{:else}<Film />{/if}</span>
  <div class="text">
    <strong title={item.title}>{item.title}</strong>
    <p>
      <span role="status">{t(item.error === 'interrupted' ? 'interrupted' : item.state)}</span>
      {#if item.state === 'running' || item.state === 'converting'}
        {#if known}<b>{percent(item.progress)}</b>{/if}
        {#if item.bytesPerSec}<span>{t('speed', { speed: formatBytes(item.bytesPerSec) })}</span>{/if}
        {#if item.etaSec}<span>{remaining(item.etaSec)}</span>{/if}
      {:else if item.state === 'failed'}
        <span class="reason">{problemText(item.error)} {#if item.path}{t('kept')}{/if}</span>
      {:else if item.state === 'done'}
        <span class="file" title={item.path}>{fileName(item.path)}</span>
      {:else}
        <span>{qualityName(item.quality)}</span>
      {/if}
    </p>
    {#if active && item.state !== 'waiting'}
      <div class={['bar', { known }]} role="progressbar" aria-label={item.title} aria-valuemin="0" aria-valuemax="100" aria-valuenow={known ? Math.round(item.progress * 100) : undefined}>
        <i style:transform={known ? `scaleX(${item.progress})` : undefined}></i>
      </div>
    {/if}
  </div>
  <div class="actions">
    {#if active}
      <IconButton label={t('cancel', { title: item.title })} onclick={() => void attempt(() => call('dl_cancel', { id: item.id }))}><X /></IconButton>
    {:else}
      {#if item.state !== 'done'}<Button size="sm" onclick={() => void retry(item)}><RotateCcw />{t('retry')}</Button>{/if}
      {#if item.path}
        <Button size="sm" onclick={() => void attempt(() => call('file_open', { path: item.path }))}><Play />{t('open')}</Button>
        <IconButton label={t('reveal')} onclick={() => void attempt(() => call('reveal_path', { path: item.path }))}><FolderOpen /></IconButton>
      {/if}
    {/if}
  </div>
</li>

<style>
  li { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto; align-items: center; gap: 16px; padding: 14px 0; }
  li + :global(li) { border-top: 1px solid var(--line); }
  .kind { display: grid; place-items: center; height: 44px; border-radius: var(--r-small); background: var(--hover); color: var(--muted); }
  .kind :global(svg) { width: 21px; height: 21px; stroke-width: 1.7; }
  .running .kind, .converting .kind, .done .kind { background: rgb(var(--accent-rgb) / 0.14); color: var(--accent); }
  .text { display: grid; gap: 3px; }
  strong { font-size: 15px; font-weight: 620; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  p { display: flex; flex-wrap: wrap; gap: 0 14px; min-width: 0; color: var(--muted); font-size: 13.5px; font-variant-numeric: tabular-nums; }
  p b { color: var(--text); font-weight: 620; }
  .failed [role='status'] { color: var(--bad); font-weight: 600; }
  .reason { text-wrap: pretty; }
  .file { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .bar { height: 6px; margin-top: 6px; border-radius: 3px; background: var(--press); overflow: hidden; }
  .bar i { display: block; width: 40%; height: 100%; border-radius: 3px; background: var(--accent); animation: slide 1.4s infinite ease-in-out; }
  .bar.known i { width: 100%; border-radius: 0; transform-origin: 0 50%; transition: transform 0.3s linear; animation: none; }
  @keyframes slide { from { transform: translateX(-100%); } to { transform: translateX(250%); } }
  .actions { display: flex; align-items: center; gap: 6px; }
</style>
