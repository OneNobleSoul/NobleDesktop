<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { programName } from '$lib/games/playtime';
  import { call } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Game } from '$lib/types';
  import Chips from '../../parts/Chips.svelte';
  import Pill from '../../parts/Pill.svelte';
  import Section from '../../parts/Section.svelte';

  interface Props { known: Game[] }
  let { known }: Props = $props();
  const t = translator({
    title: ['Erkannte Spiele', 'Recognized games'], hint: ['Klick ein Spiel an, wenn es nicht zählen soll.', 'Click a game if it should not count.'],
    own: ['Eigene Spiele', 'Your own games'], ownHint: ['Fehlt eins? Trag den Namen seiner Datei ein.', 'Is one missing? Enter the name of its file.'],
    placeholder: ['Zum Beispiel game.exe', 'For example game.exe'], none: ['Noch kein eigenes Spiel eingetragen.', 'No game of your own entered yet.'],
    invalid: ['Bitte nur den Namen der Datei, zum Beispiel game.exe, ohne Ordner.', 'Only the name of the file please, for example game.exe, without folders.'],
    open: ['Gerade offen', 'Open right now'], add: ['{name} als Spiel eintragen', 'Add {name} as a game'],
  });

  let programs = $state.raw<string[]>([]);
  const g = $derived(app.settings.games);
  const offered = $derived(programs.filter((name) => !g.extra.includes(name)));

  const load = () => void attempt(() => call('games_programs')).then((list) => list && (programs = list));
  $effect(load);
  const toggle = (id: string) => patch({ games: { skip: g.skip.includes(id) ? g.skip.filter((x) => x !== id) : [...g.skip, id] } });
  const save = (extra: string[]) => patch({ games: { extra } });
  const parse = (input: string) => {
    const value = programName(input);
    return value ? { value } : { error: t('invalid') };
  };
</script>

<!-- Somebody starts the game and comes back to add it. -->
<svelte:window onfocus={load} />

<Section title={known.length ? t('title') : ''} hint={t('hint')} id="games-known">
  {#if known.length}
    <div class="pills" role="group" aria-label={t('title')}>
      {#each known as { id, name } (id)}<Pill pressed={!g.skip.includes(id)} onclick={() => toggle(id)}>{name}</Pill>{/each}
    </div>
  {/if}
  <div class="own">
    <h3>{t('own')}</h3>
    <p>{t('ownHint')}</p>
  </div>
  <Chips values={g.extra} label={t('own')} placeholder={t('placeholder')} empty={t('none')} {parse} onchange={save} />
  {#if offered.length}
    <div class="open" role="group" aria-label={t('open')}>
      <span aria-hidden="true">{t('open')}</span>
      {#each offered as name (name)}<Button size="sm" aria-label={t('add', { name })} onclick={() => save([...g.extra, name])}><Plus />{name}</Button>{/each}
    </div>
  {/if}
</Section>

<style>
  .pills, .open { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .own { margin-top: 10px; }
  h3 { font-weight: 650; }
  p, .open span { color: var(--muted); font-size: 13px; }
  .open span { margin-right: 6px; }
</style>
