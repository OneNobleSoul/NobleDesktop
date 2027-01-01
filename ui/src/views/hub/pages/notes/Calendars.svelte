<script lang="ts">
  // Calendars that are connected: by a secret link or from a file, with colour, problems and switches, and
  // when to remind. A link is like a password, so it is never shown again.
  import CalendarPlus from '@lucide/svelte/icons/calendar-plus';
  import CalendarX from '@lucide/svelte/icons/calendar-x';
  import FileUp from '@lucide/svelte/icons/file-up';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import { tick } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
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
  import { pickFile } from '../../util/files';
  import CalendarRow from './CalendarRow.svelte';
  import { refusal } from './problems';

  const t = translator({
    empty: ['Deine Termine neben deinen Notizen', 'Your appointments next to your notes'],
    hint: ['Füge den geheimen Link deines Kalenders ein. NobleDesktop liest ihn nur und ändert dort nichts.', 'Paste the secret link of your calendar. NobleDesktop only reads it and changes nothing there.'],
    mine: ['Deine Kalender', 'Your calendars'], connect: ['Kalender verbinden', 'Connect a calendar'],
    loading: ['Die Kalender werden gelesen.', 'Reading the calendars.'],
    failed: ['Die Kalender lassen sich nicht lesen', 'The calendars cannot be read'], retry: ['Noch einmal', 'Try again'],
    load: ['Jetzt laden', 'Load now'], loadingNow: ['Lädt', 'Loading'],
    link: ['Geheimer Link', 'Secret link'], add: ['Hinzufügen', 'Add'], reading: ['Wird gelesen', 'Reading'],
    file: ['Datei wählen', 'Choose a file'], fileHint: ['Kalender mit der Endung .ics', 'Calendars ending in .ics'],
    secret: ['Der Link ist wie ein Passwort. Er liegt verschlüsselt auf diesem PC und wird hier nicht mehr angezeigt.', 'The link is like a password. It is stored encrypted on this PC and is not shown here again.'],
    full: ['Mehr als 10 Kalender gehen nicht. Entferne zuerst einen.', 'There can be at most 10 calendars. Remove one first.'],
    where: ['Wo finde ich den Link?', 'Where do I find the link?'],
    google: ['Öffne im Browser die Einstellungen des Kalenders. Unter „Kalender integrieren“ steht die Privatadresse im iCal-Format.', 'Open the settings of the calendar in the browser. The secret address in iCal format is under “Integrate calendar”.'],
    outlook: ['Öffne im Browser die Einstellungen, dann „Kalender“ und „Freigegebene Kalender“. Veröffentliche den Kalender und kopiere den ICS-Link.', 'Open the settings in the browser, then “Calendar” and “Shared calendars”. Publish the calendar and copy the ICS link.'],
    icloud: ['Schalte beim Teilen des Kalenders „Öffentlicher Kalender“ ein und kopiere den Link.', 'Turn on “Public Calendar” when you share the calendar and copy the link.'],
    nextcloud: ['Teile den Kalender mit einem Link und wähle im Menü daneben „Abonnement-Link kopieren“.', 'Share the calendar with a link and choose “Copy subscription link” in the menu next to it.'],
    off: ['Der Kalender ist ausgeschaltet', 'The calendar is switched off'], offHint: ['Termine werden weder geladen noch angezeigt. Deine Kalender bleiben gemerkt.', 'Appointments are neither loaded nor shown. Your calendars are kept.'], on: ['Einschalten', 'Switch on'],
    remindTitle: ['Vor Terminen erinnern', 'Remind before appointments'], remindHint: ['In der Insel und als Benachrichtigung von Windows. Ganztägige Termine melden sich nicht.', 'In the island and as a Windows notification. All-day appointments do not remind.'],
    remind: ['Erinnern', 'Remind'], never: ['Nie', 'Never'], minutes: ['{n} Minuten vorher', '{n} minutes before'],
  });
  const LIMIT = 10;
  const REMIND = [0, 5, 10, 15, 30];
  const PLACES = [['Google', 'google'], ['Outlook', 'outlook'], ['iCloud', 'icloud'], ['Nextcloud', 'nextcloud']] as const;

  let list = $state.raw<CalendarInfo[] | null>(null);
  let problem = $state('');
  let attempts = $state(0);
  let link = $state('');
  let error = $state('');
  let fileError = $state('');
  let adding = $state(false);
  let refreshing = $state(false);
  let root = $state<HTMLFormElement>();

  async function load(): Promise<CalendarInfo[]> {
    try {
      problem = '';
      return await call('calendar_list');
    } catch (e) {
      problem = e instanceof Error ? e.message : String(e);
      throw e;
    }
  }
  $effect(() => {
    void attempts;
    return live('calendars', load, (next) => (list = next));
  });

  const lead = $derived(app.settings.calendar.remindMin);
  /** Another number can come from a file with settings. */
  const choices = $derived([...new Set([...REMIND, lead])].sort((a, b) => a - b).map((n) => ({ value: String(n), label: n ? t('minutes', { n }) : t('never') })));

  async function add(draft: { link: string; path: string }): Promise<void> {
    if (adding) return;
    adding = true;
    error = fileError = '';
    const added = await attempt(() => call('calendar_add', { draft: { ...draft, name: '', color: '' } }));
    adding = false;
    if (!added) return;
    if (draft.path) fileError = refusal(added.problem, true);
    else error = refusal(added.problem);
    if (added.calendar && draft.link) link = '';
    // The field was switched off meanwhile, and a wrong link wants to be corrected.
    else if (draft.link) void tick().then(() => root?.querySelector('input')?.select());
  }
  async function choose(): Promise<void> {
    const path = await pickFile('any');
    if (path) await add({ link: '', path });
  }
  async function refresh(): Promise<void> {
    refreshing = true;
    list = (await attempt(() => call('calendar_refresh', {}))) ?? list;
    refreshing = false;
  }
</script>

{#snippet form()}
  <form bind:this={root} onsubmit={(e) => { e.preventDefault(); void add({ link: link.trim(), path: '' }); }}>
    <TextField bind:value={link} label={t('link')} placeholder="https://" maxlength={4096} {error} disabled={adding} oninput={() => (error = '')} />
    <Button type="submit" variant="primary" disabled={adding || !link.trim()}>{t(adding ? 'reading' : 'add')}</Button>
    <Button title={t('fileHint')} disabled={adding} onclick={() => void choose()}><FileUp />{t('file')}</Button>
  </form>
  {#if fileError}<p class="bad" role="alert">{fileError}</p>{/if}
  <details>
    <summary>{t('where')}</summary>
    <dl>
      {#each PLACES as [name, text] (name)}<dt>{name}</dt><dd>{t(text)}</dd>{/each}
    </dl>
  </details>
  <small>{t('secret')}</small>
{/snippet}

{#if !enabled('calendar')}
  <Empty icon={CalendarPlus} title={t('off')} text={t('offHint')}><Button variant="primary" onclick={() => patch({ modules: { calendar: true } })}>{t('on')}</Button></Empty>
{:else if !list}
  {#if problem}
    <Empty icon={CalendarX} title={t('failed')} text={problem}><Button onclick={() => attempts++}>{t('retry')}</Button></Empty>
  {:else}
    <p role="status">{t('loading')}</p>
  {/if}
{:else}
  {#if list.length}
    <Section title={t('mine')}>
      {#snippet aside()}
        <Button disabled={refreshing} onclick={() => void refresh()}><RotateCw class={refreshing ? 'turning' : ''} />{t(refreshing ? 'loadingNow' : 'load')}</Button>
      {/snippet}
      <ul>{#each list as calendar (calendar.id)}<CalendarRow {calendar} canRemind={lead > 0} />{/each}</ul>
    </Section>
    <Section title={t('connect')} hint={list.length < LIMIT ? t('hint') : t('full')} id="calendar-links">
      {#if list.length < LIMIT}{@render form()}{/if}
    </Section>
  {:else}
    <div class="first">
      <Empty icon={CalendarPlus} title={t('empty')} text={t('hint')} />
      <Section id="calendar-links">{@render form()}</Section>
    </div>
  {/if}
  <Section title={t('remindTitle')} hint={t('remindHint')} id="calendar-reminders">
    <Field label={t('remind')}>
      <Select label={t('remindTitle')} value={String(lead)} options={choices} onchange={(n) => patch({ calendar: { remindMin: Number(n) } })} />
    </Field>
  </Section>
{/if}

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  ul > :global(li + li) { border-top: 1px solid var(--line); }
  form { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 10px; }
  form :global(.field) { flex: 1 1 260px; }
  .first { display: grid; gap: 4px; }
  .first :global(.empty) { padding-bottom: 20px; }
  details { border-radius: var(--r-tile); background: var(--hover); }
  summary { padding: 11px 16px; border-radius: inherit; font-weight: 600; cursor: pointer; }
  dl { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 10px 20px; margin: 0; padding: 4px 16px 16px; }
  dt { font-weight: 650; }
  dd { margin: 0; color: var(--muted); text-wrap: pretty; }
  .bad { color: color-mix(in srgb, #e2485c 70%, var(--text)); }
  small, p:not(.bad) { color: var(--muted); font-size: 13.5px; text-wrap: pretty; }
  @media (prefers-reduced-motion: no-preference) {
    :global(.calendars .turning) { animation: turn 1.1s linear infinite; }
  }
  @keyframes -global-turn { to { rotate: 1turn; } }
</style>
