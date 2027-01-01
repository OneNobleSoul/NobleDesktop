<script lang="ts">
  import BrushCleaning from '@lucide/svelte/icons/brush-cleaning';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import Button from '$lib/components/Button.svelte';
  import { formatBytes, formatNumber, local, translator } from '$lib/state/i18n.svelte';
  import Check from '../../parts/Check.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import { clean, cleanup, RECYCLE_BIN, scan } from './job.svelte';

  const t = translator({
    start: ['Nachsehen, was sich ansammelt', 'See what has piled up'],
    startText: ['Das Suchen löscht nichts. Du entscheidest danach, was wegkann.', 'Searching deletes nothing. You decide afterwards what can go.'],
    scan: ['Suchen', 'Search'], again: ['Neu suchen', 'Search again'],
    scanning: ['Ich sehe nach. Das dauert ein paar Sekunden.', 'Having a look. This takes a few seconds.'],
    cleaning: ['Wird gelöscht', 'Deleting'],
    failed: ['Das hat nicht geklappt', 'That did not work'],
    clean: ['Hier ist alles sauber', 'Everything is clean'], cleanText: ['Schau in ein paar Wochen wieder vorbei.', 'Come back in a few weeks.'],
    statement: ['Gelöscht werden {files} Dateien: {list}.', '{files} files will be deleted: {list}.'],
    safe: ['Deine Dokumente, Bilder und Downloads bleiben unberührt.', 'Your documents, pictures and downloads stay untouched.'],
    gone: ['Was im Papierkorb liegt, ist danach endgültig weg.', 'What is in the Recycle Bin is gone for good afterwards.'],
    nothing: ['Nichts ausgewählt.', 'Nothing selected.'],
    free: ['{size} freigeben', 'Free up {size}'],
    files: ['{n} Dateien', '{n} files'], admin: ['Ohne Administratorrechte bleibt ein Teil davon liegen', 'Without administrator rights some of it stays'],
    freed: ['{size} freigegeben', '{size} freed up'],
    removed: ['{n} Dateien gelöscht.', '{n} files deleted.'], skipped: ['{n} waren in Benutzung oder geschützt und sind geblieben.', '{n} were in use or protected and have stayed.'],
    binTitle: ['Papierkorb endgültig leeren?', 'Empty the Recycle Bin for good?'],
    binText: ['{n} Dateien mit {size} aus dem Papierkorb lassen sich danach nicht mehr wiederherstellen.', '{n} files with {size} in the Recycle Bin cannot be restored afterwards.'],
    binConfirm: ['Endgültig löschen', 'Delete for good'],
  });

  let asking = $state(false);
  const biggest = $derived(Math.max(1, ...cleanup.categories.map((c) => c.bytes)));
  const chosen = $derived(cleanup.categories.filter((c) => cleanup.chosen.includes(c.id)));
  const bytes = $derived(chosen.reduce((n, c) => n + c.bytes, 0));
  const files = $derived(chosen.reduce((n, c) => n + c.files, 0));
  const bin = $derived(chosen.find((c) => c.id === RECYCLE_BIN));
  const empty = $derived(cleanup.categories.every((c) => c.bytes === 0));
  const busy = $derived(cleanup.phase === 'cleaning');

  function toggle(id: string, on: boolean): void {
    cleanup.chosen = on ? [...cleanup.chosen, id] : cleanup.chosen.filter((x) => x !== id);
  }
</script>

{#if cleanup.phase === 'idle'}
  <Empty icon={BrushCleaning} title={t('start')} text={t('startText')}><Button variant="primary" onclick={() => void scan()}>{t('scan')}</Button></Empty>
{:else if cleanup.phase === 'scanning'}
  <div class="busy" role="status"><i></i>{t('scanning')}</div>
{:else if cleanup.phase === 'failed'}
  <Empty icon={TriangleAlert} title={t('failed')} text={cleanup.error}><Button onclick={() => void scan()}>{t('again')}</Button></Empty>
{:else}
  {#if cleanup.result}
    <div class="result" role="status">
      <strong>{t('freed', { size: formatBytes(cleanup.result.freedBytes) })}</strong>
      <p>{t('removed', { n: formatNumber(cleanup.result.removed) })} {#if cleanup.result.skipped}{t('skipped', { n: formatNumber(cleanup.result.skipped) })}{/if}</p>
    </div>
  {/if}
  {#if empty}
    <Empty icon={BrushCleaning} title={t('clean')} text={t('cleanText')}><Button onclick={() => void scan()}><RefreshCw />{t('again')}</Button></Empty>
  {:else}
    <ul>
      {#each cleanup.categories as c (c.id)}
        {const name = $derived(local(c.name))}
        <li class={{ off: !cleanup.chosen.includes(c.id) }}>
          <Check checked={cleanup.chosen.includes(c.id)} label={name} onchange={(on) => toggle(c.id, on)} />
          <span><strong>{name}</strong><small>{local(c.detail)}, {t('files', { n: formatNumber(c.files) })}{#if c.needsAdmin}. {t('admin')}{/if}</small></span>
          <i class="bar"><b style:width="{(c.bytes / biggest) * 100}%"></b></i>
          <output>{formatBytes(c.bytes)}</output>
        </li>
      {/each}
    </ul>
    <footer>
      <p>{chosen.length ? t('statement', { files: formatNumber(files), list: chosen.map((c) => local(c.name)).join(', ') }) : t('nothing')} {chosen.length ? t(bin ? 'gone' : 'safe') : ''}</p>
      <Button variant="ghost" disabled={busy} onclick={() => void scan()}><RefreshCw />{t('again')}</Button>
      <Button variant="primary" class="go" disabled={busy || !chosen.length} onclick={() => (bin ? (asking = true) : void clean())}>{busy ? t('cleaning') : t('free', { size: formatBytes(bytes) })}</Button>
    </footer>
  {/if}
{/if}
{#if asking && bin}
  <Confirm title={t('binTitle')} text={t('binText', { n: formatNumber(bin.files), size: formatBytes(bin.bytes) })} confirm={t('binConfirm')} danger onconfirm={() => void clean()} onclose={() => (asking = false)} />
{/if}

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: 22px minmax(0, 1fr) minmax(80px, 26%) 84px; align-items: center; gap: 18px; min-height: 66px; }
  li + li { border-top: 1px solid var(--line); }
  span { display: grid; }
  li strong { font-size: 16px; font-weight: 650; }
  small { color: var(--muted); font-size: 13px; }
  output { font: 650 17px/1 var(--font); font-variant-numeric: tabular-nums; text-align: right; }
  .bar { height: 10px; }
  .bar b { display: block; height: 100%; min-width: 4px; border-radius: 0 4px 4px 0; background: var(--accent); transition: width 0.5s var(--ease), background 0.2s; }
  .off .bar b { background: rgb(var(--text-rgb) / 0.25); }
  .off output { color: var(--muted); }
  footer { display: flex; align-items: center; gap: 12px; }
  footer p { flex: 0 1 62ch; margin-right: auto; color: var(--muted); text-wrap: pretty; }
  footer :global(.go) { height: 44px; padding: 0 22px; font-size: 15px; }
  .result { display: grid; gap: 4px; }
  .result strong { font: 720 38px/1.1 var(--font-display); letter-spacing: -0.02em; }
  .result p { color: var(--muted); font-size: 15px; }
  .busy { display: grid; justify-items: center; gap: 20px; padding: 90px 0; color: var(--muted); }
  .busy i { width: 200px; height: 6px; border-radius: 3px; background: linear-gradient(90deg, transparent, var(--accent), transparent) 0 0 / 60% 100% no-repeat, var(--hover); animation: sweep 1.3s infinite ease-in-out; }
  @keyframes sweep { from { background-position: -150% 0, 0 0; } to { background-position: 250% 0, 0 0; } }
</style>
