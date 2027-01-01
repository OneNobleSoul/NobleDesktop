<script lang="ts">
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import IconButton from '../../components/IconButton.svelte';
  import { formatDate, translator } from '../../state/i18n.svelte';
  import { flag, text } from '../config';
  import { nextDay, onDay, partOf } from '../data/appointments';
  import { isoDay, monthWeeks, parseDay } from '../data/calendar';
  import { useMinutes } from '../data/now.svelte';
  import { useReminders, useTasks } from '../data/sources';
  import { useAppointments } from '../data/useAppointments.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    previous: ['Voriger Monat', 'Previous month'],
    next: ['Nächster Monat', 'Next month'],
    today: ['Zurück zu heute', 'Back to today'],
    week: ['Woche {n}', 'Week {n}'],
    more: ['und {n} weitere', 'and {n} more'],
    until: ['bis {time}', 'until {time}'],
    untitled: ['Termin ohne Titel', 'Appointment without a title'],
  });

  const minute = useMinutes();
  const tasks = useTasks();
  const reminders = useReminders();

  const today = $derived(isoDay(new Date(minute.ms)));
  const now = $derived(parseDay(today)!);
  /** Months away from the current one, so the view follows into the next month by itself. */
  let shift = $state(0);
  const sunday = $derived(text(widget, 'weekStart') === 'sunday');
  const first = $derived(new Date(now.getFullYear(), now.getMonth() + shift, 1));
  const weeks = $derived(monthWeeks(first.getFullYear(), first.getMonth(), sunday));
  const names = $derived(weeks[0]!.days.map((d) => formatDate(d.date, { weekday: 'short' }).slice(0, 2)));

  const wanted = () => flag(widget, 'appointments');
  const shown = useAppointments(() => [weeks[0]!.days[0]!.iso, nextDay(weeks.at(-1)!.days[6]!.iso)], wanted);
  /** The list of today stays when another month is open. */
  const ofToday = useAppointments(() => [today, nextDay(today)], () => shift !== 0 && wanted());

  /** `end` is when it is over. */
  interface Entry { time: string; text: string; end?: number }
  const entries = $derived.by(() => {
    const byDay = new Map<string, Entry[]>();
    const add = (day: string, entry: Entry) => day && byDay.set(day, [...(byDay.get(day) ?? []), entry]);
    const days = weeks.flatMap((week) => week.days.map((d) => d.iso));
    const addAll = (list: typeof shown.value, day: string) => {
      for (const a of onDay(list, day)) {
        const { from, until } = partOf(a, day);
        // One that goes on from yesterday stands before the others, like a whole day.
        add(day, { time: from, text: `${from || (until && t('until', { time: until }))} ${a.title || t('untitled')}`.trim(), end: a.endAt });
      }
    };
    for (const day of days) addAll(shown.value, day);
    if (shift && !days.includes(today)) addAll(ofToday.value, today);
    if (flag(widget, 'marks')) {
      for (const x of reminders.value) if (x.enabled) add(x.at.slice(0, 10), { time: x.at.slice(11, 16), text: `${x.at.slice(11, 16)} ${x.text}` });
      for (const x of tasks.value) if (!x.done) add(x.due, { time: '24:00', text: x.title });
    }
    // Whole days first, then by time, and tasks at the end.
    for (const list of byDay.values()) list.sort((a, b) => a.time.localeCompare(b.time));
    return byDay;
  });
  const title = (iso: string): string | undefined => {
    const list = entries.get(iso);
    if (!list) return undefined;
    return [...list.slice(0, 6).map((entry) => entry.text), ...(list.length > 6 ? [t('more', { n: list.length - 6 })] : [])].join('\n');
  };
  /** What is still to come today. */
  const agenda = $derived((entries.get(today) ?? []).filter(({ end = Infinity }) => end > minute.ms));
</script>

<div class={['calendar', { numbered: flag(widget, 'weekNumbers') }]} style:--rows={weeks.length}>
  <section class="today" aria-hidden="true">
    <p>{formatDate(now, { weekday: 'long' })}</p>
    <b>{now.getDate()}</b>
    <ul>{#each agenda.slice(0, 4) as entry, i (i)}<li>{entry.text}</li>{/each}</ul>
  </section>

  <section class="month">
    <header>
      <h3>{formatDate(first, { month: 'long' })} <span>{first.getFullYear()}</span></h3>
      {#if shift}<button type="button" class="back" onclick={() => (shift = 0)}>{t('today')}</button>{/if}
      <IconButton label={t('previous')} size={28} onclick={() => shift--}><ChevronLeft /></IconButton>
      <IconButton label={t('next')} size={28} onclick={() => shift++}><ChevronRight /></IconButton>
    </header>
    <div class="grid" role="grid" aria-label={formatDate(first, { month: 'long', year: 'numeric' })}>
      <div class="row names" role="row">
        <i class="number"></i>
        {#each names as name (name)}<span role="columnheader">{name}</span>{/each}
      </div>
      {#each weeks as week (week.days[0]!.iso)}
        <div class="row" role="row">
          <i class="number" title={t('week', { n: week.number })}>{week.number}</i>
          {#each week.days as d (d.iso)}
            <span
              role="gridcell"
              class={['day', { out: !d.inMonth, weekend: d.weekend, now: d.iso === today && d.inMonth, marked: d.inMonth && entries.has(d.iso) }]}
              aria-current={d.iso === today ? 'date' : undefined}
              title={d.inMonth ? title(d.iso) : undefined}
            >{d.day}</span>
          {/each}
        </div>
      {/each}
    </div>
  </section>
</div>

<style>
  .calendar { position: absolute; inset: 0; display: flex; gap: 22px; padding: var(--pad); }
  .month { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 6px; }
  header { display: flex; align-items: center; margin: -4px -6px 0 0; }
  h3 { flex: 1; min-width: 0; font: 650 17px/1.2 var(--font-display); letter-spacing: -0.01em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  h3 span { color: var(--muted); font-weight: 450; }
  .back { border: 0; border-radius: 7px; padding: 4px 8px; margin-right: 4px; background: var(--quiet); font-size: 12px; font-weight: 600; white-space: nowrap; }
  .grid { flex: 1; min-height: 0; display: grid; grid-template-rows: auto repeat(var(--rows), minmax(0, 1fr)); font-variant-numeric: tabular-nums; }
  .row { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); align-items: center; justify-items: center; min-height: 0; }
  .numbered .row { grid-template-columns: minmax(0, 0.8fr) repeat(7, minmax(0, 1fr)); }
  .number { display: none; font-style: normal; font-size: 11px; color: var(--muted); opacity: 0.8; }
  .numbered .number { display: block; }
  .names { font-size: 12px; color: var(--muted); padding-bottom: 2px; }
  .day { position: relative; isolation: isolate; display: grid; place-items: center; width: 100%; height: 100%; max-height: 40px; font-weight: 550; }
  .weekend { color: var(--muted); }
  .out { opacity: 0.45; font-weight: 400; }
  .now { color: var(--on-accent); font-weight: 750; }
  .now::before { content: ''; position: absolute; z-index: -1; height: min(100%, 36px); aspect-ratio: 1; border-radius: 50%; background: var(--accent); }
  .marked::after { content: ''; position: absolute; bottom: 9%; width: 4px; height: 4px; border-radius: 2px; background: var(--accent2); }
  .now.marked::after { background: var(--on-accent); }

  .today { display: none; flex: 0 0 34%; flex-direction: column; min-width: 0; }
  .today p { font: 600 clamp(14px, 6cqh, 20px)/1.2 var(--font-display); color: var(--accent); }
  .today b { font: 680 min(46cqh, 24cqw)/0.86 var(--font-display); letter-spacing: -0.05em; margin: 0.06em 0 0 -0.04em; font-variant-numeric: tabular-nums; }
  ul { margin: auto 0 0; padding: 0; list-style: none; display: grid; gap: 3px; font-size: 13px; }
  li { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; padding-left: 10px; position: relative; }
  li::before { content: ''; position: absolute; left: 0; top: 0.5em; width: 4px; height: 4px; border-radius: 2px; background: var(--accent2); }

  @container (min-width: 400px) and (min-aspect-ratio: 7/5) {
    .today { display: flex; }
  }
  @container (max-width: 200px) or (max-height: 200px) {
    .month { display: none; }
    .today { display: flex; flex: 1; }
    .today b { font-size: min(62cqh, 52cqw); }
    .today p { font-size: clamp(13px, 13cqh, 20px); }
  }
  @container (min-width: 320px) and (max-height: 200px) {
    .month { display: flex; gap: 0; }
    .today { flex: 0 0 34%; }
    .day { font-size: 12px; }
    .names { font-size: 11px; }
    .today b { font-size: 50cqh; }
  }
  @container (max-height: 200px) { ul { display: none; } .today { justify-content: center; } }
</style>
