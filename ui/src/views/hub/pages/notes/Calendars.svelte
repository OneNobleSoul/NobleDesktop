<script lang="ts">
  // Calendars that are connected: by a secret link or from a file, with colour, problems and switches, and
  // when to remind. A link is like a password, so it is never shown again.
  import CalendarPlus from '@lucide/svelte/icons/calendar-plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Select from '$lib/components/Select.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { CalendarInfo } from '$lib/types';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Kalender verbinden', 'Connect a calendar'],
    hint: ['Füge den geheimen Link deines Kalenders ein. NobleDesktop liest ihn nur und ändert dort nichts.', 'Paste the secret link of your calendar. NobleDesktop only reads it and changes nothing there.'],
    link: ['Link', 'Link'], add: ['Hinzufügen', 'Add'], remove: ['{name} entfernen', 'Remove {name}'], failed: ['Dieser Link lässt sich nicht lesen.', 'This link cannot be read.'],
    off: ['Der Kalender ist ausgeschaltet', 'The calendar is switched off'], on: ['Einschalten', 'Switch on'],
    remindTitle: ['Vor Terminen erinnern', 'Remind before appointments'],
    remind: ['Erinnern', 'Remind'], never: ['Nie', 'Never'], minutes: ['{n} Minuten vorher', '{n} minutes before'],
  });
  const REMIND = ['0', '5', '10', '15', '30'];

  let list = $state.raw<CalendarInfo[]>([]);
  let link = $state('');
  let error = $state('');
  let busy = $state(false);

  $effect(() => live('calendars', () => call('calendar_list'), (next) => (list = next)));

  async function add(): Promise<void> {
    busy = true;
    const added = await attempt(() => call('calendar_add', { draft: { link: link.trim(), path: '', name: '', color: '' } }));
    busy = false;
    error = added?.problem ? t('failed') : '';
    if (added?.calendar) link = '';
  }
</script>

{#if enabled('calendar')}
  <Section title={t('title')} hint={t('hint')} id="calendar-links">
    <form onsubmit={(e) => { e.preventDefault(); void add(); }}>
      <TextField bind:value={link} label={t('link')} placeholder="https://" {error} />
      <Button type="submit" variant="primary" disabled={busy || !link.trim()}>{t('add')}</Button>
    </form>
    <div>
      {#each list as calendar (calendar.id)}
        <Field label={calendar.name} hint={calendar.place}>
          <IconButton label={t('remove', { name: calendar.name })} onclick={() => void attempt(() => call('calendar_remove', { id: calendar.id }))}><X /></IconButton>
        </Field>
      {/each}
    </div>
  </Section>
  <Section title={t('remindTitle')} id="calendar-reminders">
    <Field label={t('remind')}>
      <Select label={t('remindTitle')} value={String(app.settings.calendar.remindMin)} options={REMIND.map((n) => ({ value: n, label: n === '0' ? t('never') : t('minutes', { n }) }))} onchange={(n) => patch({ calendar: { remindMin: Number(n) } })} />
    </Field>
  </Section>
{:else}
  <Empty icon={CalendarPlus} title={t('off')} text={t('hint')}><Button variant="primary" onclick={() => patch({ modules: { calendar: true } })}>{t('on')}</Button></Empty>
{/if}

<style>
  form { display: flex; align-items: flex-start; gap: 10px; }
  form :global(.field) { flex: 1; }
</style>
