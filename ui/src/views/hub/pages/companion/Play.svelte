<script lang="ts">
  // The games from the menu of the animal, for everybody who looks for them here.
  import CircleOff from '@lucide/svelte/icons/circle-off';
  import Cookie from '@lucide/svelte/icons/cookie';
  import Crosshair from '@lucide/svelte/icons/crosshair';
  import Moon from '@lucide/svelte/icons/moon';
  import Volleyball from '@lucide/svelte/icons/volleyball';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { CompanionAct } from '$lib/types';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Spielen', 'Play'],
    lead: ['Geht auch direkt am Tier: Rechtsklick öffnet sein Menü. Den Ball kannst du mit der Maus werfen.', 'Also works on the animal itself: a right-click opens its menu. You can throw the ball with the mouse.'],
    ball: ['Ball werfen', 'Throw the ball'], putAway: ['Ball wegräumen', 'Put the ball away'], treat: ['Leckerli geben', 'Give a treat'], laser: ['Laserpointer', 'Laser pointer'], nap: ['Schlafen legen oder wecken', 'Take a nap or wake up'],
  });
  const games = [['ball', Volleyball], ['putAway', CircleOff], ['treat', Cookie], ['laser', Crosshair], ['nap', Moon]] as const;
  const play = (act: CompanionAct) => attempt(() => call('companion_do', { act }));
</script>

<Section title={t('title')} id="play">
  <p>{t('lead')}</p>
  <div>
    {#each games as [act, Icon] (act)}<Button disabled={!enabled('companion')} onclick={() => play(act)}><Icon size={16} />{t(act)}</Button>{/each}
  </div>
</Section>

<style>
  p { margin: 0 0 14px; color: var(--muted); }
  div { display: flex; flex-wrap: wrap; gap: 8px; }
</style>
