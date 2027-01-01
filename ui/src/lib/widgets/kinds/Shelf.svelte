<script lang="ts">
  import Grip from '@lucide/svelte/icons/grip';
  import Inbox from '@lucide/svelte/icons/inbox';
  import X from '@lucide/svelte/icons/x';
  import IconButton from '../../components/IconButton.svelte';
  import { attempt } from '../../components/toast.svelte';
  import { call, items } from '../../ipc';
  import { enabled } from '../../state/app.svelte';
  import { formatBytes, translator } from '../../state/i18n.svelte';
  import type { ShelfItem } from '../../types';
  import { isPreview } from '../context';
  import { useShelf } from '../data/sources';
  import FileGlyph from '../parts/FileGlyph.svelte';
  import Head from '../parts/Head.svelte';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import { dragOut, dropTarget } from '../parts/drops';
  import type { WidgetProps } from '../registry';

  let {}: WidgetProps = $props();
  const t = translator({
    off: ['Die Ablage ist ausgeschaltet.', 'The shelf is switched off.'],
    title: ['Ablage', 'Shelf'],
    count: ['{n} Objekte', '{n} items'],
    one: ['1 Objekt', '1 item'],
    empty: ['Zieh Dateien hierher. Später ziehst du sie wieder heraus.', 'Drop files here. Drag them out again later.'],
    drop: ['Loslassen zum Ablegen', 'Drop to keep here'],
    failed: ['Die Ablage konnte nicht geladen werden.', 'The shelf could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
    all: ['Alle herausziehen', 'Drag all out'],
    open: ['{name} öffnen oder herausziehen', 'Open {name} or drag it out'],
    remove: ['{name} aus der Ablage nehmen', 'Take {name} off the shelf'],
    gone: ['nicht mehr da', 'no longer there'],
  });
  const live = useShelf(() => enabled('shelf'));
  const preview = isPreview();
  const sorted = $derived([...live.value].sort((a, b) => b.addedAt - a.addedAt));
  let over = $state(false);

  const add = (paths: string[]) => void attempt(() => call('shelf_add', { paths }));
  const drag = (ids: string[]) => void attempt(() => call('shelf_drag', { ids }));
  const target = preview ? () => () => {} : dropTarget((hover) => (over = hover), add);
  const describe = (item: ShelfItem): string => (!item.exists ? t('gone') : item.isDir ? '' : formatBytes(item.size));
</script>

<ModuleGate module="shelf" icon={Inbox} off={t('off')}>
  <div class={['shelf', { over }]} {@attach target}>
    {#if live.status === 'error'}
      <Hint icon={Inbox} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
    {:else if sorted.length}
      <Head title={t('title')} note={sorted.length === 1 ? t('one') : t('count', { n: sorted.length })}>
        {#if sorted.length > 1}
          <span class="all" {@attach dragOut(() => drag(sorted.filter((x) => x.exists).map((x) => x.id)))}><IconButton label={t('all')} size={28}><Grip /></IconButton></span>
        {/if}
      </Head>
      <ul>
        {#each sorted as item (item.id)}
          <li class={{ gone: !item.exists }}>
            <button type="button" class="file" title={t('open', { name: item.name })} aria-label={t('open', { name: item.name })} disabled={!item.exists}
              onclick={() => attempt(() => call('shelf_open', { id: item.id }))} {@attach dragOut(() => drag([item.id]))}>
              <span class="glyph"><FileGlyph name={item.name} folder={item.isDir} /></span>
              <b>{item.name}</b>
              {#if describe(item)}<small>{describe(item)}</small>{/if}
            </button>
            <button type="button" class="remove" aria-label={t('remove', { name: item.name })} title={t('remove', { name: item.name })} onclick={() => attempt(() => items('shelf').remove(item.id))}><X /></button>
          </li>
        {/each}
      </ul>
    {:else if live.status === 'ready'}
      <Hint icon={Inbox} text={over ? t('drop') : t('empty')} />
    {/if}
  </div>
</ModuleGate>

<style>
  .shelf { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 10px; padding: var(--pad); }
  .shelf::after { content: ''; position: absolute; inset: 7px; border: 2px dashed var(--accent); border-radius: max(4px, calc(var(--radius) - 7px)); background: rgb(var(--accent-rgb) / 0.1); opacity: 0; pointer-events: none; transition: opacity 0.15s; }
  .over::after { opacity: 1; }
  .all { cursor: grab; touch-action: none; }
  ul { flex: 1; min-height: 0; margin: 0 -6px calc(var(--pad) * -0.6); padding: 0 0 14px; list-style: none; display: grid; grid-template-columns: repeat(auto-fill, minmax(88px, 1fr)); align-content: start; gap: 2px; overflow-y: auto; mask: linear-gradient(#000 calc(100% - 14px), transparent); }
  li { position: relative; border-radius: 11px; }
  li:hover, li:focus-within { background: var(--hover); }
  .file { display: grid; justify-items: center; width: 100%; padding: 8px 6px; border: 0; border-radius: 11px; background: none; line-height: 1.3; touch-action: none; }
  .glyph { width: 46px; height: 46px; margin-bottom: 5px; }
  b, small { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { font-weight: 550; font-size: 13px; }
  small { font-size: 12px; color: var(--muted); }
  .gone .glyph { opacity: 0.35; }
  .gone b { color: var(--muted); }
  .remove { position: absolute; top: 3px; right: 3px; display: grid; place-items: center; width: 22px; height: 22px; padding: 0; border: 0; border-radius: 7px; background: color-mix(in srgb, var(--surface) 85%, var(--text)); color: var(--muted); opacity: 0; }
  .remove:hover { color: var(--text); }
  li:hover .remove, .remove:focus-visible { opacity: 1; }
  .remove :global(svg) { width: 14px; height: 14px; }
  @container (max-height: 150px) { small { display: none; } .glyph { width: 34px; height: 34px; } .shelf { gap: 4px; } }
</style>
