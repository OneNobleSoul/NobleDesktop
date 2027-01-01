<script lang="ts">
  // How far a backup or an import is. Until the first number arrives, a dialog of Windows is usually open.
  import { on } from '$lib/ipc';
  import { formatBytes, translator } from '$lib/state/i18n.svelte';
  import type { BackupProgress } from '$lib/types';

  interface Props { waiting: string }
  let { waiting }: Props = $props();

  const t = translator({
    collect: ['Bilder und Videos werden gesucht', 'Looking for pictures and videos'], write: ['Datei wird geschrieben', 'Writing the file'],
    check: ['Datei wird geprüft', 'Checking the file'], unpack: ['Datei wird entpackt', 'Unpacking the file'],
    of: ['{done} von {total}', '{done} of {total}'],
  });
  let now = $state.raw<BackupProgress | null>(null);
  $effect(() => on('backup:progress', (progress) => (now = progress)));
  const part = $derived(now?.total ? Math.min(1, now.done / now.total) : 0);
</script>

<div>
  <p role="status">{now ? t(now.stage) : waiting}</p>
  {#if now}
    <div class="bar" role="progressbar" aria-label={t(now.stage)} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(part * 100)}><i style:transform={`scaleX(${part})`}></i></div>
    <small>{t('of', { done: formatBytes(now.done), total: formatBytes(now.total) })}</small>
  {/if}
</div>

<style>
  div { display: grid; align-content: center; gap: 10px; min-height: 120px; }
  .bar { display: block; height: 8px; min-height: 0; border-radius: 4px; background: var(--press); overflow: hidden; }
  i { display: block; height: 100%; background: var(--accent); transform-origin: 0 50%; transition: transform 0.15s linear; }
  small { color: var(--muted); font-variant-numeric: tabular-nums; }
</style>
