<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Page from '../../parts/Page.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import Files from './Files.svelte';
  import Turbo from './Turbo.svelte';

  const t = translator({
    title: ['Aufräumen', 'Clean up'],
    lead: ['Platz schaffen, ohne etwas zu verlieren, das du noch brauchst.', 'Make room without losing anything you still need.'],
    files: ['Überflüssige Dateien', 'Leftover files'], turbo: ['Turbo', 'Turbo'],
  });
  const tabs = $derived((['files', 'turbo'] as const).map((id) => ({ id, label: t(id) })));
  const tab = $derived(openTab('cleanup', tabs));
</script>

<Page title={t('title')} lead={t('lead')}>
  <Tabs page="cleanup" label={t('title')} {tabs} current={tab} />
  {#if tab === 'files'}<Files />{:else}<Turbo />{/if}
</Page>
