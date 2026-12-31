<script lang="ts">
  import Bell from '@lucide/svelte/icons/bell';
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Select from '$lib/components/Select.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { items } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import type { Reminder, Repeat } from '$lib/types';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import { localIso, parseQuickReminder } from '$lib/widgets/data/quickReminder';
  import { useReminders } from '$lib/widgets/data/sources';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';
  import TimeInput from '../../parts/TimeInput.svelte';

  const t = translator({
    on: ['Erinnerungen einschalten', 'Switch on reminders'],
    onHint: ['Dein Begleiter sagt Bescheid und Windows zeigt eine Benachrichtigung.', 'Your companion tells you and Windows shows a notification.'],
    new: ['Neue Erinnerung', 'New reminder'],
    placeholder: ['Morgen 9 Uhr Zahnarzt anrufen', 'Tomorrow 9am call the dentist'],
    help: ['Schreib einfach, wann und woran. Zum Beispiel „in 20 Minuten Tee“ oder „jeden Montag 8:30 Wochenplan“.', 'Just write when and what. For example “in 20 minutes tea” or “every Monday 8:30 plan the week”.'],
    understood: ['{when}: {text}', '{when}: {text}'],
    noTime: ['Wann soll die Erinnerung kommen?', 'When should the reminder come?'], noText: ['Woran soll ich dich erinnern?', 'What should I remind you of?'],
    add: ['Merken', 'Remember'],
    list: ['Geplant', 'Planned'],
    empty: ['Keine Erinnerungen', 'No reminders'], emptyText: ['Was du oben eintippst, landet hier.', 'What you type above ends up here.'],
    at: ['Zeitpunkt', 'Time'], repeat: ['Wiederholung', 'Repeat'],
    none: ['Einmal', 'Once'], daily: ['Täglich', 'Daily'], weekdays: ['Werktags', 'On weekdays'], weekly: ['Wöchentlich', 'Weekly'], monthly: ['Monatlich', 'Monthly'],
    active: ['{text} aktiv', '{text} active'],
    remove: ['{text} löschen', 'Delete {text}'], removed: ['Erinnerung gelöscht', 'Reminder deleted'], undo: ['Rückgängig', 'Undo'],
    failed: ['Die Erinnerungen lassen sich nicht laden: {error}', 'The reminders cannot be loaded: {error}'],
  });

  const store = items('reminders');
  const reminders = useReminders();
  const clock = useMinutes();
  let draft = $state('');
  let tried = $state(false);
  const repeats: Repeat[] = ['none', 'daily', 'weekdays', 'weekly', 'monthly'];

  const read = $derived(parseQuickReminder(draft, new Date(clock.ms)));
  const list = $derived([...reminders.value].sort((a, b) => Number(b.enabled) - Number(a.enabled) || a.at.localeCompare(b.at)));
  const when = (d: Date) => formatDate(d, { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' });
  const hint = $derived.by(() => {
    if (!draft.trim()) return t('help');
    if (read.ok) return `${t('understood', { when: when(read.value.at), text: read.value.text })}${read.value.repeat === 'none' ? '' : `, ${t(read.value.repeat)}`}`;
    return tried ? t(read.missing === 'time' ? 'noTime' : 'noText') : t('help');
  });

  async function add(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    tried = true;
    if (!read.ok) return;
    const { text, at, repeat } = read.value;
    if (await attempt(() => store.save({ text, at: localIso(at), repeat, enabled: true }))) {
      draft = '';
      tried = false;
    }
  }
  const save = (r: Reminder, part: Partial<Reminder>) => void attempt(() => store.save({ ...$state.snapshot(r), ...part }));
  async function remove(r: Reminder): Promise<void> {
    const copy = $state.snapshot(r);
    if (!(await attempt(() => store.remove(r.id).then(() => true)))) return;
    toast(t('removed'), { action: { label: t('undo'), run: () => void attempt(() => store.save(copy)) } });
  }
</script>

<Section title={t('new')} id="reminders">
  <form onsubmit={add}>
    <TextField bind:value={draft} label={t('new')} placeholder={t('placeholder')} maxlength={300} />
    <Button type="submit" variant="primary" disabled={!draft.trim()}><Plus />{t('add')}</Button>
  </form>
  <p class={{ ok: draft.trim() !== '' && read.ok, bad: tried && draft.trim() !== '' && !read.ok }} aria-live="polite">{hint}</p>
</Section>

<Section title={t('list')}>
  {#if reminders.status === 'error'}
    <p role="alert">{t('failed', { error: reminders.error })}</p>
  {:else if list.length}
    <ul>
      {#each list as r (r.id)}
        <li class={{ off: !r.enabled }}>
          <Toggle checked={r.enabled} label={t('active', { text: r.text })} onchange={(enabled) => save(r, { enabled })} />
          <span class="selectable">{r.text}</span>
          <TimeInput type="datetime-local" label={t('at')} value={r.at} onchange={(at) => save(r, { at, enabled: true, lastFired: 0 })} />
          <Select label={t('repeat')} value={r.repeat} options={repeats.map((id) => ({ value: id, label: t(id) }))} onchange={(repeat) => save(r, { repeat })} />
          <IconButton label={t('remove', { text: r.text })} onclick={() => void remove(r)}><X /></IconButton>
        </li>
      {/each}
    </ul>
  {:else if reminders.status === 'ready'}
    <Empty icon={Bell} title={t('empty')} text={t('emptyText')} />
  {/if}
</Section>

<Field label={t('on')} hint={t('onHint')}><Toggle checked={app.settings.modules.reminders} label={t('on')} onchange={(on) => patch({ modules: { reminders: on } })} /></Field>

<style>
  form { display: flex; gap: 8px; max-width: 760px; }
  form :global(.field) { flex: 1; }
  form :global(input), form :global(.btn) { height: 44px; font-size: 15px; }
  p { color: var(--muted); }
  .ok { color: var(--text); font-weight: 600; }
  .bad { color: var(--bad); font-weight: 600; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 12px; min-height: 54px; }
  li + li { border-top: 1px solid var(--line); }
  span { flex: 1; min-width: 0; font-weight: 600; font-size: 15px; overflow-wrap: anywhere; }
  .off span { color: var(--muted); }
</style>
