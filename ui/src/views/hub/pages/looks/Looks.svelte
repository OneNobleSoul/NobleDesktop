<script lang="ts">
  import Save from '@lucide/svelte/icons/save';
  import SearchX from '@lucide/svelte/icons/search-x';
  import Upload from '@lucide/svelte/icons/upload';
  import Button from '$lib/components/Button.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { app } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { AppearancePart } from '$lib/types';
  import Empty from '../../parts/Empty.svelte';
  import Pill from '../../parts/Pill.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import { hub } from '../../state/hub.svelte';
  import { applyLook, importLook } from './actions';
  import AutoLook from './AutoLook.svelte';
  import { matches, tagList } from './compose';
  import { library, loadLooks, watchLooks } from './library.svelte';
  import LookCard from './LookCard.svelte';
  import SaveLook from './SaveLook.svelte';
  import Stage from './Stage.svelte';
  import { tagName } from './tags';

  const t = translator({
    gallery: ['Galerie', 'Gallery'],
    auto: ['Nach Uhrzeit', 'By time'],
    views: ['Ansichten', 'Views'],
    search: ['Looks durchsuchen', 'Search looks'],
    all: ['Alle', 'All'],
    own: ['Eigene', 'Own'],
    more: ['Mehr', 'More'],
    mine: ['Dein Desktop, noch nicht gesichert', 'Your desktop, not saved yet'],
    save: ['Sichern', 'Save'],
    saveHint: ['Jetzigen Desktop als Look sichern', 'Save the current desktop as a look'],
    import: ['Importieren', 'Import'],
    none: ['Kein Look passt dazu', 'No look matches'],
    noneText: ['Versuch ein anderes Wort oder nimm den Filter heraus.', 'Try another word or remove the filter.'],
    reset: ['Filter zurücksetzen', 'Clear filter'],
    failed: ['Die Looks lassen sich nicht laden', 'The looks cannot be loaded'],
    retry: ['Nochmal versuchen', 'Try again'],
  });

  const OWN = 'own:';
  const FIRST_TAGS = 6;
  let selected = $state(hub.look ?? app.settings.activeLook ?? '');
  let keep = $state<AppearancePart[]>([]);
  let query = $state('');
  let tag = $state('');
  let allTags = $state(false);
  let dialog = $state<'save' | 'edit' | null>(null);

  const tab = $derived(openTab('looks', [{ id: 'gallery' }, { id: 'auto' }] as const));
  const look = $derived(library.looks.find((l) => l.id === selected) ?? null);
  const tags = $derived(tagList(library.looks));
  const hasOwn = $derived(library.looks.some((l) => !l.builtin));
  const shown = $derived(library.looks.filter((l) => (tag === OWN ? !l.builtin && matches(l, query, '') : matches(l, query, tag))));

  $effect(watchLooks);
  $effect(() => {
    if (hub.look) selected = hub.look;
  });

  async function load(): Promise<void> {
    const imported = await importLook();
    if (imported) selected = imported.id;
  }
</script>

<div class="looks">
  <div class="gallery">
    <Tabs page="looks" label={t('views')} current={tab} tabs={[{ id: 'gallery', label: t('gallery') }, { id: 'auto', label: t('auto') }]} />
    {#if tab === 'auto'}
      <AutoLook {selected} onselect={(id) => (selected = id)} />
    {:else if library.state === 'failed'}
      <Empty icon={SearchX} title={t('failed')}><Button onclick={() => void loadLooks()}>{t('retry')}</Button></Empty>
    {:else}
      <div class="bar">
        <TextField bind:value={query} type="search" label={t('search')} placeholder={t('search')} />
        <Button title={t('saveHint')} onclick={() => (dialog = 'save')}><Save />{t('save')}</Button>
        <Button onclick={() => void load()}><Upload />{t('import')}</Button>
      </div>
      <div class="tags">
        <Pill pressed={tag === ''} onclick={() => (tag = '')}>{t('all')}</Pill>
        {#if hasOwn}<Pill pressed={tag === OWN} onclick={() => (tag = tag === OWN ? '' : OWN)}>{t('own')}</Pill>{/if}
        {#each allTags ? tags : tags.slice(0, FIRST_TAGS) as id (id)}<Pill pressed={tag === id} onclick={() => (tag = tag === id ? '' : id)}>{local(tagName(id))}</Pill>{/each}
        {#if !allTags && tags.length > FIRST_TAGS}<Button variant="ghost" size="sm" onclick={() => (allTags = true)}>{t('more')}</Button>{/if}
      </div>
      {#if !app.settings.activeLook}
        <button type="button" class="mine" aria-pressed={!look} onclick={() => (selected = '')}>{t('mine')}</button>
      {/if}
      <div class="grid">
        {#each shown as item (item.id)}
          <LookCard look={item} selected={item.id === look?.id} active={item.id === app.settings.activeLook} onselect={() => (selected = item.id)} onapply={() => void applyLook(item, keep)} />
        {/each}
      </div>
      {#if library.state === 'ready' && !shown.length}
        <Empty icon={SearchX} title={t('none')} text={t('noneText')}><Button onclick={() => { query = ''; tag = ''; }}>{t('reset')}</Button></Empty>
      {/if}
    {/if}
  </div>
  {#if library.state === 'ready'}
    <Stage {look} bind:keep onselect={(id) => (selected = id)} onsave={() => (dialog = 'save')} onedit={() => (dialog = 'edit')} />
  {/if}
</div>
{#if dialog}
  <SaveLook look={dialog === 'edit' && look ? look : undefined} onsaved={(id) => (selected = id)} onclose={() => (dialog = null)} />
{/if}

<style>
  .looks { display: grid; grid-template-columns: minmax(290px, 0.72fr) minmax(0, 1fr); height: 100%; }
  .looks > :global(.stage) { container-type: inline-size; }
  .gallery { display: grid; grid-template-columns: minmax(0, 1fr); align-content: start; gap: 16px; padding: 18px 26px 32px; overflow: hidden auto; }
  .bar { display: flex; flex-wrap: wrap; gap: 8px; }
  .bar :global(.field) { flex: 1 1 130px; }
  .bar :global(.btn) { height: 34px; padding: 0 12px; }
  .tags { display: flex; flex-wrap: wrap; gap: 6px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(168px, 1fr)); gap: 10px 4px; margin: 0 -7px; }
  .mine { justify-self: start; padding: 0; border: 0; background: transparent; color: var(--muted); font-weight: 600; text-decoration: underline; text-decoration-color: var(--accent); text-underline-offset: 5px; }
  .mine[aria-pressed='true'] { color: var(--text); }
  @container sheet (min-width: 1300px) { .grid { grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); } }
  @container sheet (max-width: 800px) { .gallery { padding-inline: 18px; } .grid { grid-template-columns: 1fr; } }
</style>
