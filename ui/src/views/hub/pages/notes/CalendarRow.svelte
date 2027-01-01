<script lang="ts">
  // One calendar of the list. What can be changed about it unfolds below.
  import LockOpen from '@lucide/svelte/icons/lock-open';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { formatDate, formatNumber, locale, translator } from '$lib/state/i18n.svelte';
  import { relativeTime } from '$lib/tools/time';
  import type { CalendarChange, CalendarInfo } from '$lib/types';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import ColorInput from '../../parts/ColorInput.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import { refusal, trouble } from './problems';

  interface Props { calendar: CalendarInfo; /** False when reminding is switched off for all of them. */ canRemind: boolean }
  let { calendar, canRemind }: Props = $props();

  const t = translator({
    loaded: ['{when} geladen', 'Loaded {when}'], now: ['gerade eben', 'just now'], never: ['Noch nicht geladen', 'Not loaded yet'], show: ['Anzeigen', 'Show'], showName: ['{name} anzeigen', 'Show {name}'],
    remind: ['Erinnern', 'Remind'], remindName: ['An Termine aus {name} erinnern', 'Remind of appointments in {name}'],
    edit: ['{name} bearbeiten', 'Edit {name}'], name: ['Name', 'Name'], color: ['Farbe', 'Colour'],
    plain: ['Unverschlüsselt: im selben Netz können andere mitlesen.', 'Not encrypted: others in the same network can read along.'],
    skipped: ['{n} Einträge konnten nicht vollständig gelesen werden.', '{n} entries could not be read completely.'], one: ['1 Eintrag konnte nicht vollständig gelesen werden.', '1 entry could not be read completely.'],
    link: ['Link ersetzen', 'Replace the link'], replace: ['Ersetzen', 'Replace'], reading: ['Wird gelesen', 'Reading'],
    remove: ['Entfernen', 'Remove'], ask: ['{name} entfernen?', 'Remove {name}?'],
    askText: ['NobleDesktop vergisst den Kalender mit seinen Terminen. Der Kalender selbst bleibt, wie er ist.', 'NobleDesktop forgets the calendar and its appointments. The calendar itself stays as it is.'],
  });

  const uid = $props.id();
  const clock = useMinutes();
  let open = $state(false);
  let asking = $state(false);
  let link = $state('');
  let error = $state('');
  let busy = $state(false);

  const { id, name, place } = $derived(calendar);
  const when = $derived.by(() => {
    if (!calendar.updatedAt) return t('never');
    const text = clock.ms - calendar.updatedAt < 60_000 ? t('now') : relativeTime(calendar.updatedAt, clock.ms, locale.current);
    return t('loaded', { when: text }).replace(/^./, (c) => c.toUpperCase());
  });
  const time = $derived.by(() => {
    if (!calendar.updatedAt) return '';
    const at = new Date(calendar.updatedAt);
    const isToday = at.toDateString() === new Date(clock.ms).toDateString();
    return formatDate(at, { ...(isToday ? {} : { day: 'numeric', month: 'long' }), hour: '2-digit', minute: '2-digit' });
  });

  const change = (part: CalendarChange) => attempt(() => call('calendar_update', { id, change: part }));
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** A drag through the colours would save dozens of times a second. */
  function paint(color: string): void {
    clearTimeout(timer);
    timer = setTimeout(() => void change({ color }), 250);
  }
  async function replace(): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    const done = await change({ link: link.trim() });
    busy = false;
    if (!done) return;
    error = refusal(done.problem);
    if (done.calendar) link = '';
  }
</script>

<li class={{ hidden: !calendar.enabled }}>
  <div class="main">
    <i style:background={calendar.color}></i>
    <div class="about"><strong title={name}>{name}</strong><small title={place}>{place === name ? '' : `${place} · `}{when}</small></div>
    <label><span aria-hidden="true">{t('show')}</span><Toggle checked={calendar.enabled} label={t('showName', { name })} onchange={(enabled) => void change({ enabled })} /></label>
    <label><span aria-hidden="true">{t('remind')}</span><Toggle checked={calendar.remind && calendar.enabled && canRemind} disabled={!calendar.enabled || !canRemind} label={t('remindName', { name })} onchange={(remind) => void change({ remind })} /></label>
    <IconButton label={t('edit', { name })} active={open} aria-expanded={open} aria-controls={uid} onclick={() => (open = !open)}><Pencil /></IconButton>
  </div>
  {#if calendar.problem}<p class="bad" role="status"><TriangleAlert />{trouble(calendar, time)}</p>{/if}
  {#if !calendar.encrypted}<p><LockOpen />{t('plain')}</p>{/if}
  {#if calendar.skipped}<p>{calendar.skipped === 1 ? t('one') : t('skipped', { n: formatNumber(calendar.skipped) })}</p>{/if}
  {#if open}
    <div class="edit" id={uid}>
      <Field label={t('name')}><TextField value={name} label={t('name')} maxlength={60} placeholder={place} onchange={(e) => void change({ name: e.currentTarget.value })} /></Field>
      <Field label={t('color')}><ColorInput label={t('color')} value={calendar.color} onchange={paint} /></Field>
      {#if calendar.kind === 'link'}
        <Field label={t('link')} stacked>
          <form onsubmit={(e) => { e.preventDefault(); void replace(); }}>
            <TextField bind:value={link} label={t('link')} placeholder="https://" maxlength={4096} {error} disabled={busy} oninput={() => (error = '')} />
            <Button type="submit" disabled={busy || !link.trim()}>{t(busy ? 'reading' : 'replace')}</Button>
          </form>
        </Field>
      {/if}
      <Button variant="danger" size="sm" onclick={() => (asking = true)}><Trash2 />{t('remove')}</Button>
    </div>
  {/if}
</li>
{#if asking}
  <Confirm title={t('ask', { name })} text={t('askText')} confirm={t('remove')} danger onconfirm={() => void attempt(() => call('calendar_remove', { id }))} onclose={() => (asking = false)} />
{/if}

<style>
  li { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; padding: 14px 0; }
  .main { display: flex; align-items: center; gap: 16px; }
  i { flex: none; width: 14px; height: 14px; border-radius: 5px; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.2); }
  .hidden i, .hidden .about { opacity: 0.6; }
  .about { flex: 1; display: grid; gap: 1px; min-width: 0; }
  strong, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-size: 15px; font-weight: 650; }
  small { color: var(--muted); font-size: 13px; }
  label { display: flex; align-items: center; gap: 8px; font-size: 13.5px; }
  p { display: flex; align-items: flex-start; gap: 8px; padding-left: 30px; color: var(--muted); font-size: 13.5px; text-wrap: pretty; }
  p > :global(svg) { flex: none; width: 15px; height: 15px; margin-top: 2px; }
  .bad { color: var(--text); }
  .bad > :global(svg) { color: var(--warn); }
  .edit { display: grid; gap: 4px; margin: 4px 0 2px 30px; padding: 6px 16px 14px; border-radius: var(--r-tile); background: var(--hover); }
  .edit > :global(.btn) { justify-self: start; }
  form { display: flex; align-items: flex-start; gap: 10px; }
  form :global(.field) { flex: 1; }
</style>
