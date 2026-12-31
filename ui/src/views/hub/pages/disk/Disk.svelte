<script lang="ts">
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import HardDrive from '@lucide/svelte/icons/hard-drive';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, formatNumber, translator } from '$lib/state/i18n.svelte';
  import type { SystemStats } from '$lib/types';
  import Note from '../../parts/Note.svelte';
  import Page from '../../parts/Page.svelte';
  import { pickFile } from '../../util/files';
  import { percent } from '../../util/format';
  import { cancelScan, disk, openFolder, resetScan, startScan } from './scan.svelte';
  import NodeList from './NodeList.svelte';
  import { bySize, crumbs } from './paths';
  import Treemap from './Treemap.svelte';

  const t = translator({
    title: ['Speicherplatz', 'Disk space'],
    lead: ['Zeigt dir, was viel Platz braucht. Gelöscht wird hier nichts, das machst du im Explorer.', 'Shows you what takes up a lot of space. Nothing is deleted here, you do that in Explorer.'],
    drives: ['Laufwerk wählen', 'Choose a drive'],
    used: ['{used} von {total} belegt', '{used} of {total} used'], free: ['{free} frei', '{free} free'],
    folder: ['Nur einen Ordner ansehen', 'Look at one folder only'],
    scanning: ['{path} wird durchsucht', 'Searching {path}'], found: ['{files} Dateien, {size}', '{files} files, {size}'], cancel: ['Abbrechen', 'Cancel'],
    failed: ['Die Suche ist nicht zu Ende gekommen. {error}', 'The search did not finish. {error}'],
    other: ['Anderes Laufwerk', 'Another drive'], again: ['Neu suchen', 'Search again'],
    path: ['Pfad', 'Path'], reveal: ['Im Explorer zeigen', 'Show in Explorer'],
    empty: ['Dieser Ordner ist leer.', 'This folder is empty.'],
  });

  let drives = $state.raw<SystemStats['disks']>([]);
  let hovered = $state<string | null>(null);
  const nodes = $derived(disk.node ? bySize(disk.node.children) : []);

  $effect(() => {
    if (disk.phase === 'idle' || disk.phase === 'failed') void attempt(() => call('stats_get')).then((s) => s && (drives = s.disks));
  });

  const rootOf = (mount: string) => (/^[a-z]:$/i.test(mount) ? `${mount}\\` : mount);
  async function chooseFolder(): Promise<void> {
    const path = await pickFile('folder');
    if (path) await startScan(path);
  }
  async function go(path: string): Promise<void> {
    hovered = null;
    await openFolder(path);
  }
</script>

<Page title={t('title')} lead={t('lead')}>
  {#snippet actions()}
    {#if disk.phase === 'ready'}<Button variant="ghost" onclick={resetScan}>{t('other')}</Button><Button onclick={() => void startScan(disk.root)}>{t('again')}</Button>{/if}
  {/snippet}

  {#if disk.phase === 'ready' && disk.node}
    <div class="result">
      <div class="where">
        <nav aria-label={t('path')}>
          {#each crumbs(disk.root, disk.node.path) as crumb, i (crumb.path)}
            {#if i}<ChevronRight aria-hidden="true" />{/if}
            <button type="button" aria-current={crumb.path === disk.node.path ? 'location' : undefined} onclick={() => void go(crumb.path)}>{crumb.name}</button>
          {/each}
        </nav>
        <span>{t('found', { files: formatNumber(disk.node.files), size: formatBytes(disk.node.bytes) })}</span>
        <Button size="sm" onclick={() => void attempt(() => call('reveal_path', { path: disk.node!.path }))}><FolderOpen />{t('reveal')}</Button>
      </div>
      {#if nodes.length}
        <div class={['view', { loading: disk.loading }]}>
          <Treemap {nodes} total={disk.node.bytes} {hovered} onhover={(path) => (hovered = path)} onopen={(n) => void go(n.path)} />
          <NodeList {nodes} total={disk.node.bytes} {hovered} onhover={(path) => (hovered = path)} onopen={(n) => void go(n.path)} />
        </div>
      {:else}
        <p>{t('empty')}</p>
      {/if}
    </div>
  {:else if disk.phase === 'scanning'}
    <div class="scan" role="status">
      <strong>{t('scanning', { path: disk.root })}</strong>
      <span>{t('found', { files: formatNumber(disk.progress?.files ?? 0), size: formatBytes(disk.progress?.bytes ?? 0) })}</span>
      <i></i>
      <small>{disk.progress?.current ?? ''}</small>
      <Button onclick={() => void cancelScan()}>{t('cancel')}</Button>
    </div>
  {:else}
    {#if disk.phase === 'failed'}<Note tone="warn">{t('failed', { error: disk.progress?.error ?? '' })}</Note>{/if}
    <div class="drives" role="group" aria-label={t('drives')}>
      {#each drives as d (d.mount)}
        <button type="button" onclick={() => void startScan(rootOf(d.mount))}>
          <HardDrive />
          <strong>{d.label || d.mount} <span>{d.label ? d.mount : ''}</span></strong>
          <em>{t('free', { free: formatBytes(d.total - d.used) })}</em>
          <i><b class={{ full: d.used / d.total > 0.9 }} style:width={`${(d.used / d.total) * 100}%`}></b></i>
          <small>{t('used', { used: formatBytes(d.used), total: formatBytes(d.total) })}</small><small class="part">{percent(d.used / d.total)}</small>
        </button>
      {/each}
    </div>
    <div><Button onclick={() => void chooseFolder()}><FolderOpen />{t('folder')}</Button></div>
  {/if}
</Page>

<style>
  .result { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; }
  .where { display: flex; align-items: center; gap: 16px; }
  nav { display: flex; flex-wrap: wrap; align-items: center; gap: 2px; flex: 1; min-width: 0; }
  nav button { max-width: 260px; padding: 4px 8px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 16px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  nav button:first-child { margin-left: -8px; }
  nav button:hover { background: var(--hover); color: var(--text); }
  nav button[aria-current] { color: var(--text); }
  nav :global(svg) { width: 15px; height: 15px; color: var(--muted); }
  .where > span { color: var(--muted); font-variant-numeric: tabular-nums; }
  .view { display: grid; grid-template-columns: minmax(0, 1fr) clamp(230px, 30%, 330px); gap: 24px; transition: opacity 0.15s; }
  .loading { opacity: 0.6; }
  .scan { display: grid; justify-items: center; gap: 10px; padding: 70px 0; text-align: center; }
  .scan strong { font: 680 22px/1.3 var(--font-display); }
  .scan span { font-size: 16px; font-variant-numeric: tabular-nums; }
  .scan small { max-width: 60ch; height: 20px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .scan i { width: 260px; height: 6px; margin: 8px 0 2px; border-radius: 3px; background: linear-gradient(90deg, transparent, var(--accent), transparent) 0 0 / 60% 100% no-repeat, var(--hover); animation: sweep 1.3s infinite ease-in-out; }
  @keyframes sweep { from { background-position: -150% 0, 0 0; } to { background-position: 250% 0, 0 0; } }
  .drives { display: grid; margin: 0 -18px; }
  .drives button { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto; align-items: center; gap: 4px 14px; padding: 18px; border: 0; border-radius: var(--r-tile); background: transparent; text-align: left; }
  .drives button:hover { background: var(--hover); }
  .drives :global(svg) { grid-row: span 3; align-self: center; width: 34px; height: 34px; stroke-width: 1.4; color: var(--accent); }
  .drives strong { font: 650 20px/1.2 var(--font-display); }
  .drives strong span { color: var(--muted); font-weight: 500; }
  .drives em { font-style: normal; font-weight: 650; font-size: 16px; }
  .drives i { grid-column: 2 / -1; height: 10px; margin: 6px 0 2px; border-radius: 5px; background: rgb(var(--text-rgb) / 0.14); overflow: hidden; }
  .drives b { display: block; height: 100%; border-radius: 5px; background: var(--accent); }
  .drives b.full { background: var(--bad); }
  .drives small { color: var(--muted); font-size: 13px; }
  .part { text-align: right; }
  p { color: var(--muted); }
</style>
