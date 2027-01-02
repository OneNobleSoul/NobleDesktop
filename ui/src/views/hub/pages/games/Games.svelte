<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Page from '../../parts/Page.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import Agents from './Agents.svelte';
  import Crosshairs from './Crosshairs.svelte';
  import Play from './Play.svelte';
  import Profiles from './Profiles.svelte';
  import Sensitivity from './Sensitivity.svelte';

  const t = translator({
    title: ['Spiele', 'Games'],
    play: ['Spielen', 'Playing'], profiles: ['Profile', 'Profiles'], crosshair: ['Fadenkreuze', 'Crosshairs'], aim: ['Empfindlichkeit', 'Sensitivity'], agents: ['Agenten', 'Agents'],
    riot: [
      'NobleDesktop wird nicht von Riot Games unterstützt und gibt nicht die Ansichten oder Meinungen von Riot Games oder von Personen wieder, die offiziell an deren Spielen arbeiten. Riot Games und alle dazugehörigen Inhalte sind Marken oder eingetragene Marken von Riot Games, Inc.',
      'NobleDesktop isn’t endorsed by Riot Games and doesn’t reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.',
    ],
  });
  const tabs = $derived((['play', 'profiles', 'crosshair', 'aim', 'agents'] as const).map((id) => ({ id, label: t(id) })));
  const tab = $derived(openTab('games', tabs));
</script>

<Page title={t('title')}>
  <Tabs page="games" label={t('title')} {tabs} current={tab} />
  {#if tab === 'play'}<Play />{:else if tab === 'profiles'}<Profiles />{:else if tab === 'crosshair'}<Crosshairs />{:else if tab === 'aim'}<Sensitivity />{:else}<Agents />{/if}
  {#if tab === 'crosshair' || tab === 'agents'}<p class="riot">{t('riot')}</p>{/if}
</Page>

<style>
  .riot { max-width: 78ch; color: var(--muted); font-size: 12px; text-wrap: pretty; }
</style>
