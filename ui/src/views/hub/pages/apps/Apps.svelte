<script lang="ts">
  import PackageIcon from '@lucide/svelte/icons/package';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import SearchX from '@lucide/svelte/icons/search-x';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, formatDate, formatNumber, translator } from '$lib/state/i18n.svelte';
  import type { InstalledApp } from '$lib/types';
  import AppIcon from '../../parts/AppIcon.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Page from '../../parts/Page.svelte';
  import { listApps, type AppOrder } from './sort';

  const t = translator({
    title: ['Programme', 'Programs'],
    lead: ['Was auf deinem PC installiert ist und wie viel Platz es braucht.', 'What is installed on your PC and how much space it takes.'],
    search: ['Name oder Hersteller', 'Name or publisher'],
    order: ['Sortieren', 'Sort'], size: ['Größe', 'Size'], name: ['Name', 'Name'], date: ['Neueste', 'Newest'],
    sum: ['{n} Programme, {size}', '{n} programs, {size}'],
    refresh: ['Liste neu laden', 'Reload list'],
    loading: ['Die Liste wird gelesen.', 'Reading the list.'],
    failed: ['Die Liste lässt sich nicht lesen', 'The list cannot be read'],
    none: ['Kein Programm passt dazu', 'No program matches'],
    version: ['Version {v}', 'Version {v}'], unknown: ['Größe unbekannt', 'Size unknown'],
    uninstall: ['Deinstallieren', 'Uninstall'],
    ask: ['{name} deinstallieren?', 'Uninstall {name}?'],
    askText: ['NobleDesktop startet das eigene Deinstallationsprogramm von {name}. Folge dort den Anweisungen, du kannst es auch noch abbrechen.', 'NobleDesktop starts the uninstaller that comes with {name}. Follow its steps, you can still cancel there.'],
    system: ['Baustein oder Treiber', 'Shared component or driver'], askSystem: ['Andere Programme oder Geräte brauchen es vielleicht. Lass es im Zweifel installiert.', 'Other programs or devices may need it. If in doubt, keep it installed.'],
    start: ['Deinstallation starten', 'Start uninstaller'],
    started: ['Das Deinstallationsprogramm von {name} läuft. Lade die Liste neu, wenn es fertig ist.', 'The uninstaller of {name} is running. Reload the list when it is done.'],
  });

  let apps = $state.raw<InstalledApp[]>([]);
  let status = $state<'loading' | 'ready' | 'failed'>('loading');
  let problem = $state('');
  let query = $state('');
  let order = $state<AppOrder>('size');
  let asking = $state<InstalledApp | null>(null);
  const shown = $derived(listApps(apps, query, order));
  const orders: AppOrder[] = ['size', 'name', 'date'];

  async function load(): Promise<void> {
    status = 'loading';
    try {
      apps = await call('apps_installed');
      status = 'ready';
    } catch (e) {
      problem = e instanceof Error ? e.message : String(e);
      status = 'failed';
    }
  }
  $effect(() => void load());

  async function uninstall(app: InstalledApp): Promise<void> {
    const ok = await attempt(() => call('app_uninstall', { id: app.id }).then(() => true));
    if (ok) toast(t('started', { name: app.name }), { action: { label: t('refresh'), run: () => void load() }, ms: 30_000 });
  }
  const installed = (iso: string) => {
    const d = new Date(`${iso}T12:00`);
    return Number.isNaN(d.getTime()) ? '' : formatDate(d, { day: 'numeric', month: 'short', year: 'numeric' });
  };
</script>

<Page title={t('title')} lead={t('lead')}>
  <div class="bar">
    <TextField bind:value={query} type="search" label={t('search')} placeholder={t('search')} />
    <Segmented label={t('order')} value={order} options={orders.map((id) => ({ value: id, label: t(id) }))} onchange={(id) => (order = id)} />
    <span>{status === 'ready' ? t('sum', { n: formatNumber(shown.length), size: formatBytes(shown.reduce((n, a) => n + a.bytes, 0)) }) : ''}</span>
    <IconButton label={t('refresh')} disabled={status === 'loading'} onclick={() => void load()}><RefreshCw /></IconButton>
  </div>
  {#if status === 'failed'}
    <Empty icon={PackageIcon} title={t('failed')} text={problem}><Button onclick={() => void load()}>{t('refresh')}</Button></Empty>
  {:else if status === 'loading' && !apps.length}
    <p role="status">{t('loading')}</p>
  {:else if !shown.length}
    <Empty icon={SearchX} title={t('none')} />
  {:else}
    <ul class={{ loading: status === 'loading' }}>
      {#each shown as app (app.id)}
        <li>
          <AppIcon name={app.name} target={app.exe} size={36} />
          <span><strong>{app.name}</strong><small>{#if app.system}<em>{t('system')}</em>{/if}{[app.publisher, app.version && t('version', { v: app.version })].filter(Boolean).join(', ')}</small></span>
          <small class="date">{installed(app.installedAt)}</small>
          <output>{app.bytes ? formatBytes(app.bytes) : t('unknown')}</output>
          <Button size="sm" onclick={() => (asking = app)}>{t('uninstall')}</Button>
        </li>
      {/each}
    </ul>
  {/if}
</Page>
{#if asking}
  {const app = $derived(asking)}
  <Confirm title={t('ask', { name: app.name })} text={app.system ? `${t('askSystem')} ${t('askText', { name: app.name })}` : t('askText', { name: app.name })} confirm={t('start')} onconfirm={() => void uninstall(app)} onclose={() => (asking = null)} />
{/if}

<style>
  .bar { display: flex; align-items: center; gap: 14px; }
  .bar :global(.field) { flex: 0 1 300px; min-width: 0; }
  .bar span:last-of-type { margin-left: auto; color: var(--muted); white-space: nowrap; font-variant-numeric: tabular-nums; }
  ul { margin: -14px 0 0; padding: 0; list-style: none; }
  .loading { opacity: 0.6; }
  li { display: grid; grid-template-columns: 36px minmax(0, 1fr) 110px 90px auto; align-items: center; gap: 18px; min-height: 64px; content-visibility: auto; contain-intrinsic-size: auto 64px; }
  li + li { border-top: 1px solid var(--line); }
  li > span:not(.app) { display: grid; }
  strong { font-weight: 650; font-size: 15px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { color: var(--muted); font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  em { margin-right: 8px; padding: 1px 7px; border-radius: 6px; background: var(--press); color: var(--text); font-style: normal; font-weight: 600; font-size: 12px; }
  output { text-align: right; font-weight: 600; font-variant-numeric: tabular-nums; }
  p { color: var(--muted); }
</style>
