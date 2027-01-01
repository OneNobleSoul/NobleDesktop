<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Page from '../../parts/Page.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import Guard from './Guard.svelte';
  import Habits from './Habits.svelte';
  import NightLight from './NightLight.svelte';
  import Reminders from './Reminders.svelte';
  import Timer from './Timer.svelte';

  const t = translator({
    title: ['Fokus', 'Focus'],
    lead: ['Eine Sache, eine Uhr, und jemand, der auf Ablenkung achtet.', 'One thing, one clock, and someone who watches out for distractions.'],
    timer: ['Timer', 'Timer'], guard: ['Wächter', 'Guard'], reminders: ['Erinnerungen', 'Reminders'], habits: ['Gewohnheiten', 'Habits'], night: ['Nachtlicht', 'Night light'],
  });
  const tabs = $derived((['timer', 'guard', 'reminders', 'habits', 'night'] as const).map((id) => ({ id, label: t(id) })));
  const tab = $derived(openTab('focus', tabs));
</script>

<Page title={t('title')} lead={t('lead')}>
  <Tabs page="focus" label={t('title')} {tabs} current={tab} />
  {#if tab === 'timer'}<Timer />{:else if tab === 'guard'}<Guard />{:else if tab === 'reminders'}<Reminders />{:else if tab === 'habits'}<Habits />{:else}<NightLight />{/if}
</Page>
