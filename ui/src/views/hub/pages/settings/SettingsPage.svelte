<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Page from '../../parts/Page.svelte';
  import PerformanceRows from '../../parts/PerformanceRows.svelte';
  import Section from '../../parts/Section.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import Backup from './Backup.svelte';
  import Discreet from './Discreet.svelte';
  import General from './General.svelte';
  import Hotkeys from './Hotkeys.svelte';
  import Island from './Island.svelte';
  import Modules from './Modules.svelte';
  import Privacy from './Privacy.svelte';
  import Report from './Report.svelte';
  import Reset from './Reset.svelte';
  import Restore from './Restore.svelte';
  import SearchFolders from './SearchFolders.svelte';

  const t = translator({
    title: ['Einstellungen', 'Settings'],
    general: ['Allgemein', 'General'], modules: ['Funktionen', 'Features'], keys: ['Tastenkürzel', 'Hotkeys'], island: ['Insel', 'Island'], search: ['Suche', 'Search'], performance: ['Leistung', 'Performance'],
    privacy: ['Datenschutz', 'Privacy'], restore: ['Sicherung', 'Backup'],
    performanceTitle: ['Bewegte Hintergründe', 'Moving wallpapers'],
  });
  const tabs = $derived((['general', 'modules', 'keys', 'island', 'search', 'performance', 'privacy', 'restore'] as const).map((id) => ({ id, label: t(id) })));
  const tab = $derived(openTab('settings', tabs));
</script>

<Page title={t('title')}>
  <Tabs page="settings" label={t('title')} {tabs} current={tab} />
  <div class="body">
    {#if tab === 'general'}<General />{:else if tab === 'modules'}<Modules />{:else if tab === 'keys'}<Hotkeys />
    {:else if tab === 'island'}<Island />{:else if tab === 'search'}<SearchFolders />
    {:else if tab === 'performance'}<Section title={t('performanceTitle')} id="performance"><PerformanceRows /></Section>
    {:else if tab === 'privacy'}<Discreet /><Privacy />{:else}<Backup /><Restore /><Report /><Reset />{/if}
  </div>
</Page>

<style>
  .body { display: grid; grid-template-columns: minmax(0, 1fr); gap: 34px; max-width: 820px; }
</style>
