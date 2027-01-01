<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import CrosshairIcon from '@lucide/svelte/icons/crosshair';
  import IconButton from '../../components/IconButton.svelte';
  import { attempt } from '../../components/toast.svelte';
  import { arrange } from '../../games/arrange';
  import { Copier } from '../../games/copier.svelte';
  import { parse } from '../../games/crosshair';
  import CrosshairScene from '../../games/CrosshairScene.svelte';
  import CrosshairView from '../../games/CrosshairView.svelte';
  import { PRESETS } from '../../games/presets';
  import { sceneFor } from '../../games/scenes';
  import { call } from '../../ipc';
  import { app } from '../../state/app.svelte';
  import { local, translator } from '../../state/i18n.svelte';
  import type { Crosshair } from '../../types';
  import { isPreview } from '../context';
  import Head from '../parts/Head.svelte';
  import Hint from '../parts/Hint.svelte';
  import type { WidgetProps } from '../registry';

  let { widget, onconfig }: WidgetProps = $props();
  const t = translator({
    title: ['Fadenkreuze', 'Crosshairs'],
    empty: ['Noch kein Fadenkreuz.', 'No crosshair yet.'],
    add: ['Hinzufügen', 'Add'],
    copy: ['Code von „{name}“ kopieren', 'Copy the code of “{name}”'],
    copied: ['Kopiert', 'Copied'],
    previous: ['Zurück', 'Previous'], next: ['Weiter', 'Next'],
    page: ['{at} von {all}', '{at} of {all}'],
  });

  const preview = isPreview();
  const list = $derived<Crosshair[]>(preview ? PRESETS.map(({ id, name, code }) => ({ id, name: local(name), code })) : app.settings.games.crosshairs);
  const copier = new Copier();

  let width = $state(0);
  let height = $state(0);
  // Without the padding and the title.
  const grid = $derived(arrange(list.length, width - 36, height - 72));
  const places = $derived(grid.columns * grid.rows);
  const pages = $derived(Math.ceil(list.length / places));
  // `shown` is chosen in the widget itself, so it is not one of the option fields.
  const page = $derived(Math.floor(Math.max(0, list.findIndex((c) => c.id === widget.config.shown)) / places));
  const visible = $derived(list.slice(page * places, (page + 1) * places));
  /** Large in a large widget, but not across all of it. */
  const zoom = $derived(places > 1 ? 4 : Math.max(6, Math.round(Math.min(width, height) / 40)));
  const turn = (by: number) => onconfig({ shown: list[((page + by + pages) % pages) * places]!.id });
  const open = () => void attempt(() => call('open_hub', { page: 'games', tab: 'crosshair' }));
</script>

{#snippet arrows()}
  <IconButton size={28} label={t('previous')} onclick={() => turn(-1)}><ChevronLeft /></IconButton>
  <IconButton size={28} label={t('next')} onclick={() => turn(1)}><ChevronRight /></IconButton>
{/snippet}

{#snippet tile(crosshair: Crosshair)}
  {const profile = $derived(parse(crosshair.code))}
  {const done = $derived(copier.done === crosshair.id)}
  <button type="button" class="tile" title={crosshair.name} aria-label={t('copy', { name: crosshair.name })} onclick={() => copier.copy(crosshair.id, crosshair.code)}>
    <span class="picture">
      <CrosshairScene scene={sceneFor(profile)}><span class="middle"><CrosshairView {profile} {zoom} /></span></CrosshairScene>
    </span>
    <span class="name">{crosshair.name}</span>
    {#if done}<span class="done" role="status"><Check aria-hidden="true" />{t('copied')}</span>{/if}
  </button>
{/snippet}

<div class="crosshairs" bind:clientWidth={width} bind:clientHeight={height}>
  {#if !visible[0]}
    <div class="empty"><Hint icon={CrosshairIcon} text={t('empty')} action={{ label: t('add'), run: open }} /></div>
  {:else if places === 1}
    <div class={['single', { several: pages > 1 }]}>
      {@render tile(visible[0])}
      {#if pages > 1}
        <span class="count" aria-hidden="true">{page + 1}/{pages}</span>
        {@render arrows()}
      {/if}
    </div>
  {:else}
    <div class="many">
      <Head title={t('title')} note={pages > 1 ? t('page', { at: page + 1, all: pages }) : ''}>{#if pages > 1}{@render arrows()}{/if}</Head>
      <ul style:grid-template="repeat({grid.rows}, minmax(0, 1fr)) / repeat({grid.columns}, minmax(0, 1fr))">
        {#each visible as crosshair (crosshair.id)}<li>{@render tile(crosshair)}</li>{/each}
      </ul>
    </div>
  {/if}
</div>

<style>
  .crosshairs { position: absolute; inset: 0; }
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .tile { position: relative; display: block; padding: 0; border: 0; background: none; text-shadow: none; }
  .picture { position: absolute; inset: 0; overflow: hidden; }
  .middle { position: absolute; inset: 0; transition: scale 0.2s var(--ease); }
  .tile:active .middle { scale: 0.94; }
  .name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-weight: 600; }
  .done { position: absolute; display: flex; align-items: center; justify-content: center; gap: 5px; background: var(--accent); color: var(--on-accent); font-weight: 650; }
  .done :global(svg) { width: 15px; height: 15px; stroke-width: 3; }

  /* One picture fills the widget. Its name and the arrows stand on a strip below. */
  .single { --strip: 40px; position: absolute; inset: 0; }
  .single .tile { width: 100%; height: 100%; }
  .single .middle { bottom: var(--strip); }
  .single .tile:focus-visible { outline-offset: -4px; border-radius: var(--radius); }
  .single :is(.name, .done, .count) { position: absolute; inset: auto 0 0; height: var(--strip); padding: 0 14px; line-height: var(--strip); text-align: center; }
  .single .name { background: rgb(0 0 0 / 0.55); color: #fff; }
  .count { display: none; color: #fff; font-weight: 600; font-variant-numeric: tabular-nums; pointer-events: none; text-shadow: none; }
  .several .name { padding-inline: 42px; }
  .single > :global(.icon) { position: absolute; bottom: 6px; left: 8px; color: rgb(255 255 255 / 0.85); }
  .single > :global(.icon:last-child) { left: auto; right: 8px; }
  .single > :global(.icon:hover) { background: rgb(255 255 255 / 0.18); color: #fff; }
  .single:has(.done) > :is(.count, :global(.icon)) { opacity: 0; }

  .many { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 12px; padding: var(--pad); }
  ul { flex: 1; min-height: 0; display: grid; gap: 10px; margin: 0; padding: 0; list-style: none; }
  li { min-width: 0; min-height: 0; }
  .many .tile { display: grid; grid-template: minmax(0, 1fr) auto / minmax(0, 1fr); gap: 5px; width: 100%; height: 100%; border-radius: 12px; }
  .many .picture { position: relative; inset: auto; border-radius: 12px; }
  .many .name { padding: 0 4px; font-size: 13px; line-height: 1.35; }
  .many .done { inset: auto 0 0; height: 24px; border-radius: 8px; font-size: 13px; }

  @container (max-width: 159px) or (max-height: 139px) {
    .single { --strip: 32px; }
    .single :is(.name, .done, .count) { padding-inline: 8px; font-size: 12.5px; }
    .several .name { padding-inline: 32px; }
    .single > :global(.icon) { bottom: 2px; left: 2px; }
    .single > :global(.icon:last-child) { right: 2px; }
  }
  /* No room for a name between the arrows. */
  @container (max-width: 129px) {
    .several .name { color: transparent; }
    .count { display: block; }
  }
  @container (max-width: 299px) { .many > :global(header > span) { display: none; } }
</style>
