<script lang="ts">
  // What NobleDesktop sets while a game runs, with one profile for each game.
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Gamepad from '@lucide/svelte/icons/gamepad-2';
  import Plus from '@lucide/svelte/icons/plus';
  import { tick } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import Select from '$lib/components/Select.svelte';
  import { toast } from '$lib/components/toast.svelte';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { GameProfile, Settings } from '$lib/types';
  import { useGames } from '$lib/widgets/data/sources';
  import Empty from '../../parts/Empty.svelte';
  import Note from '../../parts/Note.svelte';
  import Section from '../../parts/Section.svelte';
  import { library, watchLooks } from '../looks/library.svelte';
  import { focusRow } from '../../parts/focusRow.svelte';
  import ProfileEditor from './ProfileEditor.svelte';
  import { addable, ANY, blank, gameName, isCounted, isWaiting, MAX_PROFILES, summary } from './profiles';

  const t = translator({
    title: ['Profile für Spiele', 'Game profiles'],
    lead: [
      'Startet ein Spiel, stellt NobleDesktop alles so ein, wie du es hier wählst. Danach ist alles wie vorher.',
      'When a game starts, NobleDesktop sets everything the way you choose here. Afterwards everything is as it was.',
    ],
    byHand: ['Änderst du beim Spielen etwas von Hand, bleibt das so.', 'What you change by hand while playing stays that way.'],
    off: ['Das gilt erst, wenn Spiele erkannt werden.', 'This only counts once games are recognized.'], on: ['Spiele erkennen', 'Recognize games'],
    none: ['Noch kein Profil', 'No profile yet'], example: ['Zum Beispiel VALORANT mit Turbo und leiser Musik.', 'For example VALORANT with turbo and quiet music.'],
    game: ['Spiel für das neue Profil', 'Game for the new profile'], add: ['Profil anlegen', 'Add profile'],
    full: ['Mehr als {max} Profile gehen nicht. Lösche zuerst eins.', 'There can be at most {max} profiles. Delete one first.'],
    active: ['Gerade aktiv', 'Active now'],
    removed: ['Profil für „{name}“ gelöscht', 'Deleted the profile for “{name}”'], undo: ['Rückgängig', 'Undo'],
  });

  const live = useGames();
  $effect(watchLooks);
  const looks = $derived(library.state === 'ready' ? library.looks : null);
  const games = $derived(app.settings.games);
  const known = $derived(live.value.known);
  const isOn = $derived(enabled('games'));
  const now = $derived(isOn ? live.value : { running: null, profile: null });
  /** For any game the turbo of the tab Playing counts, so it is the same switch. */
  const profiles = $derived(games.profiles.map((profile) => (profile.game === ANY ? { ...profile, turbo: games.turbo } : profile)));
  const free = $derived(addable(known, games));
  const isFull = $derived(profiles.length >= MAX_PROFILES);

  let chosen = $state('');
  /** The first one again as soon as the chosen one has its profile. */
  const next = $derived(free.find(({ id }) => id === chosen) ?? free[0]);
  let opened = $state('');
  let list = $state<HTMLElement>();

  const save = (change: Partial<Settings['games']>) => patch({ games: change });
  function change(game: string, { turbo, ...rest }: Partial<GameProfile>): void {
    if (game === ANY && turbo !== undefined) return save({ turbo });
    save({ profiles: games.profiles.map((profile) => (profile.game === game ? { ...profile, ...rest, turbo: turbo ?? profile.turbo } : profile)) });
  }
  async function add(game: string): Promise<void> {
    save({ profiles: [...games.profiles, blank(game, games.turbo)] });
    opened = game;
    await tick();
    list?.lastElementChild?.querySelector('button')?.focus();
  }
  function remove(game: string): void {
    const at = games.profiles.findIndex((profile) => profile.game === game);
    const [profile] = games.profiles.slice(at);
    if (!profile) return;
    save({ profiles: games.profiles.toSpliced(at, 1) });
    void focusRow(list, at);
    // Read anew, because this page may be closed by then and `games` would be out of date.
    const restore = () => {
      const { profiles } = app.settings.games;
      if (profiles.some((other) => other.game === game)) return;
      if (profiles.length < MAX_PROFILES) save({ profiles: profiles.toSpliced(at, 0, profile) });
      else toast(t('full', { max: MAX_PROFILES }));
    };
    toast(t('removed', { name: gameName(game, known) }), { action: { label: t('undo'), run: restore } });
  }
</script>

{#snippet adder()}
  {#if isFull}
    <p class="muted">{t('full', { max: MAX_PROFILES })}</p>
  {:else if next}
    <div class={['add', { first: !profiles.length }]}>
      <Select label={t('game')} value={next.id} options={free.map(({ id, name }) => ({ value: id, label: name }))} onchange={(id) => (chosen = id)} />
      <Button variant={profiles.length ? 'soft' : 'primary'} onclick={() => void add(next.id)}><Plus />{t('add')}</Button>
    </div>
  {/if}
{/snippet}

<Section title={t('title')} id="profiles">
  <div class="intro">
    <p>{t('lead')}</p>
    <p class="muted">{t('byHand')}</p>
  </div>
  {#if !isOn}
    <Note>{t('off')}{#snippet action()}<Button size="sm" onclick={() => patch({ modules: { games: true } })}>{t('on')}</Button>{/snippet}</Note>
  {/if}
  <!-- Until then their names are not known. -->
  {#if live.status === 'loading'}
    <div aria-busy="true"></div>
  {:else if profiles.length}
    <ul bind:this={list}>
      {#each profiles as profile (profile.game)}
        {const { game } = $derived(profile)}
        {const isOpen = $derived(opened === game)}
        <li class={{ open: isOpen }}>
          <button type="button" class="line" aria-expanded={isOpen} onclick={() => (opened = isOpen ? '' : game)}>
            <span class="about"><strong>{gameName(game, known)}</strong><small>{summary(profile, looks)}</small></span>
            {#if now.profile === game}<span class="active">{t('active')}</span>{/if}
            <ChevronDown />
          </button>
          {#if isOpen}
            <div class="editor">
              <ProfileEditor {profile} {looks} waits={isWaiting(game, now, games)} counted={live.status !== 'ready' || isCounted(game, known, games)} onchange={(part) => change(game, part)} onremove={() => remove(game)} />
            </div>
          {/if}
        </li>
      {/each}
    </ul>
    {@render adder()}
  {:else}
    <Empty icon={Gamepad} title={t('none')} text={t('example')}>{@render adder()}</Empty>
  {/if}
</Section>

<style>
  .intro { display: grid; gap: 4px; }
  p { max-width: 64ch; text-wrap: pretty; }
  .muted, .intro p { color: var(--muted); }
  ul { display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; max-width: 820px; margin: 6px 0; padding: 0; list-style: none; }
  li { border-radius: var(--r-tile); transition: background 0.15s; }
  li:hover, .open { background: var(--hover); }
  .line { display: flex; align-items: center; gap: 14px; width: 100%; min-height: 60px; padding: 10px 16px; border: 0; border-radius: inherit; background: transparent; text-align: left; }
  .about { display: grid; gap: 2px; flex: 1; min-width: 0; }
  strong { font-size: 15.5px; font-weight: 650; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { color: var(--muted); font-size: 13.5px; }
  .active { flex: none; padding: 3px 10px; border-radius: 12px; background: var(--accent); color: var(--on-accent); font-size: 12.5px; font-weight: 650; }
  .line :global(svg) { flex: none; width: 18px; height: 18px; color: var(--muted); transition: transform 0.2s var(--ease); }
  .open .line :global(svg) { transform: rotate(180deg); }
  .editor { display: grid; grid-template-columns: minmax(0, 1fr); gap: 16px; padding: 4px 16px 18px; }
  .add { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .first { justify-content: center; margin-top: 10px; }
</style>
