<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import { hub } from '../../state/hub.svelte';
  import Calendars from './Calendars.svelte';
  import Week from './Week.svelte';
  import Write from './Write.svelte';

  const t = translator({ title: ['Notizen und Kalender', 'Notes and calendar'], write: ['Schreiben', 'Write'], week: ['Woche', 'Week'], calendar: ['Kalender', 'Calendar'] });
  const tabs = $derived((['write', 'week', 'calendar'] as const).map((id) => ({ id, label: t(id) })));
  const tab = $derived(openTab('notes', tabs));

  let selected = $state<string>();
  /** Monday of the open week. Null follows the calendar. */
  let monday = $state<string | null>(null);

  $effect(() => {
    if (hub.note === null) return;
    selected = hub.note;
    hub.note = null;
  });

  function show(id: string): void {
    selected = id;
    hub.tabs.notes = 'write';
  }
</script>

<div class="notes">
  <header>
    <h1>{t('title')}</h1>
    <Tabs page="notes" label={t('title')} {tabs} current={tab} />
  </header>
  {#if tab === 'write'}<Write bind:selected />{:else if tab === 'week'}<Week bind:monday onopen={show} />{:else}<div class="calendars"><Calendars /></div>{/if}
</div>

<style>
  .notes { display: grid; grid-template: auto minmax(0, 1fr) / minmax(0, 1fr); height: 100%; }
  header { display: flex; align-items: flex-end; gap: 32px; padding: 20px 28px 0; box-shadow: inset 0 -1px var(--line); }
  .calendars { overflow-y: auto; }
  .calendars > :global(*) { max-width: 820px; margin: 28px 28px 34px; }
  h1 { padding-bottom: 9px; font: 720 28px/1.1 var(--font-display); letter-spacing: -0.015em; }
</style>
