<script lang="ts">
  import CrosshairIcon from '@lucide/svelte/icons/crosshair';
  import Segmented from '$lib/components/Segmented.svelte';
  import { toast } from '$lib/components/toast.svelte';
  import { Copier } from '$lib/games/copier.svelte';
  import { MAX_CROSSHAIRS, parse } from '$lib/games/crosshair';
  import CrosshairScene from '$lib/games/CrosshairScene.svelte';
  import CrosshairView from '$lib/games/CrosshairView.svelte';
  import { PRESETS } from '$lib/games/presets';
  import { SCENES, type Scene } from '$lib/games/scenes';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Crosshair } from '$lib/types';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';
  import CrosshairAdd from './CrosshairAdd.svelte';
  import CrosshairCard from './CrosshairCard.svelte';
  import CrosshairEditor from './CrosshairEditor.svelte';
  import { focusRow } from '../../parts/focusRow.svelte';

  const t = translator({
    title: ['Deine Fadenkreuze', 'Your crosshairs'],
    hint: ['So kommt ein Code ins Spiel: Einstellungen > Fadenkreuz > Profilcode importieren.', 'To bring a code into the game: Settings > Crosshair > Import Profile Code.'],
    background: ['Hintergrund', 'Background'], corner: ['Ecke', 'Corner'], wall: ['Wand', 'Wall'], field: ['Wiese', 'Field'], sky: ['Himmel', 'Sky'],
    empty: ['Noch kein Fadenkreuz', 'No crosshair yet'], emptyText: ['Füg oben einen Code ein oder fang mit einer Vorlage an.', 'Paste a code above or start from a template.'],
    templates: ['Vorlagen', 'Templates'], templatesHint: ['Such dir eine aus und pass sie an.', 'Pick one and adjust it.'],
    full: ['Deine Liste ist mit {max} Fadenkreuzen voll. Lösche zuerst eins.', 'Your list is full with {max} crosshairs. Delete one first.'],
    unnamed: ['Fadenkreuz {n}', 'Crosshair {n}'],
    removed: ['„{name}“ gelöscht', 'Deleted “{name}”'], undo: ['Rückgängig', 'Undo'],
    about: [
      'Die Bilder können ein wenig vom Spiel abweichen. Sie zeigen das Fadenkreuz in Ruhe, also nicht, wie es beim Laufen und Schießen aufgeht.',
      'The pictures may differ a little from the game. They show the crosshair at rest, not how it opens while you move and shoot.',
    ],
  });

  const list = $derived(app.settings.games.crosshairs);
  const isFull = $derived(list.length >= MAX_CROSSHAIRS);
  const scenes = $derived(SCENES.map((value) => ({ value, label: t(value) })));
  /** The first number that is free. */
  const fallback = $derived.by(() => {
    for (let n = 1; ; n++) if (!list.some((c) => c.name === t('unnamed', { n }))) return t('unnamed', { n });
  });
  let scene = $state<Scene>('corner');
  let edited = $state.raw<Crosshair>();
  let cards = $state<HTMLElement>();
  const copier = new Copier();

  const save = (crosshairs: Crosshair[]) => patch({ games: { crosshairs } });
  const add = (name: string, code: string) => save([{ id: crypto.randomUUID(), name: name || fallback, code }, ...list]);
  function keep({ id, name, code }: Crosshair): void {
    if (id) save(list.map((c) => (c.id === id ? { id, name, code } : c)));
    else add(name, code);
    edited = undefined;
  }
  function remove(crosshair: Crosshair): void {
    const at = list.findIndex((c) => c.id === crosshair.id);
    save(list.filter((c) => c.id !== crosshair.id));
    void focusRow(cards, at);
    // Read anew, because this page may be closed by then and `list` would be out of date.
    const restore = () => {
      const { crosshairs } = app.settings.games;
      if (crosshairs.length < MAX_CROSSHAIRS) save(crosshairs.toSpliced(at, 0, crosshair));
      else toast(t('full', { max: MAX_CROSSHAIRS }));
    };
    toast(t('removed', { name: crosshair.name }), { action: { label: t('undo'), run: restore } });
  }
</script>

<Section title={t('title')} hint={t('hint')} id="crosshairs">
  {#snippet aside()}
    <div class="background">
      <span aria-hidden="true">{t('background')}</span>
      <Segmented label={t('background')} value={scene} options={scenes} onchange={(value) => (scene = value)} />
    </div>
  {/snippet}
  <CrosshairAdd {scene} {list} {fallback} onadd={add} />
  {#if list.length}
    <ul bind:this={cards}>
      {#each list as crosshair (crosshair.id)}
        <CrosshairCard {crosshair} {scene} copied={copier.done === crosshair.id} oncopy={() => copier.copy(crosshair.id, crosshair.code)} onedit={() => (edited = crosshair)} onremove={() => remove(crosshair)} />
      {/each}
    </ul>
  {:else}
    <Empty icon={CrosshairIcon} title={t('empty')} text={t('emptyText')} />
  {/if}
</Section>

<Section title={t('templates')} hint={isFull ? t('full', { max: MAX_CROSSHAIRS }) : t('templatesHint')} id="crosshair-templates">
  <div class="templates">
    {#each PRESETS as { id, name, code } (id)}
      <button type="button" disabled={isFull} onclick={() => (edited = { id: '', name: local(name), code })}>
        <span class="picture"><CrosshairScene {scene}><CrosshairView profile={parse(code)} zoom={4} /></CrosshairScene></span>
        {local(name)}
      </button>
    {/each}
  </div>
  <p>{t('about')}</p>
</Section>

{#if edited}<CrosshairEditor crosshair={edited} {scene} {scenes} sceneLabel={t('background')} onscene={(value) => (scene = value)} onsave={keep} onclose={() => (edited = undefined)} />{/if}

<style>
  .background { flex: none; display: flex; align-items: center; gap: 12px; color: var(--muted); font-size: 13px; font-weight: 600; }
  ul, .templates { display: grid; grid-template-columns: repeat(auto-fill, minmax(212px, 1fr)); gap: 22px 16px; margin: 8px 0 0; padding: 0; list-style: none; }
  .templates { grid-template-columns: repeat(auto-fill, minmax(124px, 1fr)); gap: 8px; margin: 0 -7px; }
  button { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; padding: 7px 7px 9px; border: 0; border-radius: calc(var(--r-tile) + 4px); background: transparent; color: var(--muted); font-size: 13.5px; font-weight: 600; }
  button:hover { background: var(--hover); color: var(--text); }
  button:disabled { opacity: 0.45; pointer-events: none; }
  .picture { position: relative; display: block; height: 84px; border-radius: var(--r-tile); overflow: hidden; }
  p { max-width: 78ch; color: var(--muted); font-size: 13px; text-wrap: pretty; }
  @container sheet (max-width: 800px) { .background > span { display: none; } }
</style>
