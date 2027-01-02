<script lang="ts">
  // The games from the menu of the animal, for everybody who looks for them here.
  import CircleOff from '@lucide/svelte/icons/circle-off';
  import Cookie from '@lucide/svelte/icons/cookie';
  import Crosshair from '@lucide/svelte/icons/crosshair';
  import Moon from '@lucide/svelte/icons/moon';
  import Rat from '@lucide/svelte/icons/rat';
  import Volleyball from '@lucide/svelte/icons/volleyball';
  import type { Rewards } from '$lib/companion/rewards.svelte';
  import { games, toys } from '$lib/companion/wear/names';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { TOYS } from '$lib/types';
  import Section from '../../parts/Section.svelte';
  import Still from './Still.svelte';

  interface Props { earned: Rewards }
  let { earned }: Props = $props();

  const t = translator({
    title: ['Spielen', 'Play'],
    lead: ['Geht auch direkt am Tier: Rechtsklick öffnet sein Menü. Den Ball kannst du mit der Maus werfen.', 'Also works on the animal itself: a right-click opens its menu. You can throw the ball with the mouse.'],
    leadMouse: ['Geht auch direkt am Tier: Rechtsklick öffnet sein Menü. Die Aufziehmaus kannst du packen und loslassen.', 'Also works on the animal itself: a right-click opens its menu. You can grab the wind-up mouse and let it go.'],
    toy: ['Spielzeug', 'Toy'],
    treat: ['Leckerli geben', 'Give a treat'], laser: ['Laserpointer', 'Laser pointer'], nap: ['Schlafen legen oder wecken', 'Take a nap or wake up'],
  });
  const toy = $derived(app.settings.companion.toy);
  /** The chosen one stays in the list, also when it comes from a backup. */
  const offered = $derived(TOYS.filter((id) => earned.isUnlocked(id) || id === toy));
  const acts = $derived([
    ['ball', toy === 'mouse' ? Rat : Volleyball, local(games[toy].play)], ['putAway', CircleOff, local(games[toy].away)],
    ['treat', Cookie, t('treat')], ['laser', Crosshair, t('laser')], ['nap', Moon, t('nap')],
  ] as const);
</script>

<Section title={t('title')} hint={t(toy === 'mouse' ? 'leadMouse' : 'lead')} id="play">
  {#if offered.length > 1}
    <div class="toys" role="group" aria-label={t('toy')}>
      {#each offered as id (id)}
        <button type="button" aria-pressed={id === toy} onclick={() => patch({ companion: { toy: id } })}><Still toy={id} />{local(toys[id])}</button>
      {/each}
    </div>
  {/if}
  <div class="acts">
    {#each acts as [act, Icon, label] (act)}<Button disabled={!enabled('companion')} onclick={() => attempt(() => call('companion_do', { act }))}><Icon size={16} />{label}</Button>{/each}
  </div>
</Section>

<style>
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .toys { display: grid; grid-template-columns: repeat(auto-fill, 104px); gap: 8px; }
  .toys button { display: grid; justify-items: center; align-content: start; gap: 6px; min-width: 0; padding: 8px 2px 10px; border: 0; border-radius: var(--r-tile); background: transparent; color: var(--muted); font-size: 13px; font-weight: 600; text-align: center; }
  .toys button:hover { background: var(--hover); color: var(--text); }
  .toys button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.2); color: var(--text); }
</style>
