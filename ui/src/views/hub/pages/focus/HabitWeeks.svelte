<script lang="ts">
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import type { Habit } from '$lib/types';
  import { isoDay } from '$lib/widgets/data/calendar';
  import { clicked, countOn, isDone, lastWeeks, longestStreak, streak, toneOf } from '$lib/widgets/data/habits';
  import { changeDay } from '$lib/widgets/data/habitStore';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import HabitDay from '$lib/widgets/parts/HabitDay.svelte';
  import Section from '../../parts/Section.svelte';

  interface Props { habits: Habit[] }
  let { habits }: Props = $props();
  const t = translator({
    title: ['Die letzten Wochen', 'The last weeks'],
    hint: ['Klick auf einen Tag dieser Woche, um ihn abzuhaken.', 'Click a day of this week to check it off.'],
    none: ['Heute ist ein guter Tag für den ersten Haken.', 'Today is a good day for the first tick.'],
    row: ['{n} Tage in Folge', '{n} days in a row'], rowOne: ['Seit heute dabei', 'Started today'],
    paused: ['Gerade Pause', 'Taking a break'],
    best: ['längste Serie {n}', 'longest run {n}'],
    summary: ['{title}: an {n} von {all} Tagen geschafft', '{title}: done on {n} of {all} days'],
    day: ['{day}: {count} von {goal}', '{day}: {count} of {goal}'],
    cleared: ['{title}: {count} von diesem Tag entfernt', '{title}: removed {count} from this day'],
    undo: ['Rückgängig', 'Undo'],
  });
  /** Half a year. Narrow windows show the newest part. */
  const WEEKS = 26;

  const clock = useMinutes();
  const today = $derived(isoDay(new Date(clock.ms)));
  const weeks = $derived(lastWeeks(new Date(clock.ms), WEEKS, false).map((week) => week.map((date) => ({ date, iso: isoDay(date) }))));
  const current = $derived(weeks.at(-1)!);
  const past = $derived(weeks.flat().filter(({ iso }) => iso <= today));

  const note = (habit: Habit): string => {
    const best = longestStreak(habit);
    const now = streak(habit, today);
    if (!best) return t('none');
    const state = now === 0 ? t('paused') : now === 1 ? (isDone(habit, today) ? t('rowOne') : t('paused')) : t('row', { n: now });
    return best > now && best > 1 ? `${state}, ${t('best', { n: best })}` : state;
  };
  const click = (habit: Habit, day: string) => void attempt(async () => {
    const before = countOn(habit, day);
    const cleared = habit.goal > 1 && isDone(habit, day);
    await changeDay(habit.id, day, clicked);
    if (cleared) toast(t('cleared', { title: habit.title, count: before }), { action: { label: t('undo'), run: () => void attempt(() => changeDay(habit.id, day, () => before)) } });
  });
</script>

<Section title={t('title')} hint={t('hint')}>
  <ul>
    {#each habits as habit (habit.id)}
      <li style={toneOf(habit.color)}>
        <div class="now">
          <strong>{habit.title}</strong>
          <span>{note(habit)}</span>
          <div class="week">
            {#each current as { date, iso } (iso)}<HabitDay {habit} day={date} {today} text={formatDate(date, { weekday: 'narrow' })} onclick={() => click(habit, iso)} />{/each}
          </div>
        </div>
        <div class="map" role="img" aria-label={t('summary', { title: habit.title, n: past.filter(({ iso }) => isDone(habit, iso)).length, all: past.length })}>
          {#each weeks as week, i (i)}
            <div class="column">
              <small>{week[0]!.date.getDate() <= 7 ? formatDate(week[0]!.date, { month: 'short' }) : ''}</small>
              {#each week as { date, iso } (iso)}
                {const count = $derived(countOn(habit, iso))}
                <i class={{ future: iso > today, today: iso === today }} style:--share={Math.min(1, count / habit.goal)} title={iso > today ? undefined : t('day', { day: formatDate(date, { weekday: 'long', day: 'numeric', month: 'long' }), count, goal: habit.goal })}></i>
              {/each}
            </div>
          {/each}
        </div>
      </li>
    {/each}
  </ul>
</Section>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; justify-content: space-between; gap: 32px; padding: 16px 0; }
  li + li { border-top: 1px solid var(--line); }
  .now { flex: 0 0 256px; min-width: 0; display: grid; gap: 1px; }
  strong { font-weight: 650; font-size: 15px; overflow-wrap: anywhere; }
  .now > span { color: var(--muted); font-size: 13px; }
  .week { --cell: 32px; --round: 9px; display: flex; gap: 5px; margin-top: 9px; }
  /* The end is always in view, older weeks are cut off. */
  .map { flex: 1; min-width: 0; display: flex; justify-content: flex-end; gap: 3px; padding: 2px; overflow: hidden; }
  .column { flex: none; display: grid; grid-template: 16px repeat(7, 13px) / 13px; gap: 3px; }
  small { font-size: 11px; line-height: 14px; color: var(--muted); white-space: nowrap; }
  i { border-radius: 4px; background: color-mix(in srgb, var(--tone) calc(var(--share) * 100%), rgb(var(--text-rgb) / 0.09)); }
  .future { visibility: hidden; }
  .today { box-shadow: 0 0 0 1.5px var(--text); }
</style>
