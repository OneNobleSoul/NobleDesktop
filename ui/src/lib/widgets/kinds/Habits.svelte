<script lang="ts">
  import CalendarCheck from '@lucide/svelte/icons/calendar-check-2';
  import Flame from '@lucide/svelte/icons/flame';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import IconButton from '../../components/IconButton.svelte';
  import { attempt, toast } from '../../components/toast.svelte';
  import { call, items } from '../../ipc';
  import { formatDate, translator } from '../../state/i18n.svelte';
  import type { Habit } from '../../types';
  import { flag, text } from '../config';
  import { isoDay } from '../data/calendar';
  import { clicked, countOn, isDone, sortHabits, streak, toneOf, WATER, weekOf } from '../data/habits';
  import { changeDay } from '../data/habitStore';
  import { useMinutes } from '../data/now.svelte';
  import { useHabits } from '../data/sources';
  import AddLine from '../parts/AddLine.svelte';
  import { glyphIcon } from '../parts/glyphs';
  import HabitDay from '../parts/HabitDay.svelte';
  import Head from '../parts/Head.svelte';
  import Hint from '../parts/Hint.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    title: ['Gewohnheiten', 'Habits'],
    today: ['heute {done} von {all}', '{done} of {all} today'],
    empty: ['Was möchtest du öfter tun?', 'What would you like to do more often?'],
    add: ['Zum Beispiel: Lesen', 'For example: read'],
    new: ['Neue Gewohnheit', 'New habit'],
    failed: ['Die Gewohnheiten konnten nicht geladen werden.', 'The habits could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
    edit: ['Gewohnheiten bearbeiten', 'Edit habits'],
    row: ['{n} Tage in Folge', '{n} days in a row'],
    cleared: ['{title}: {count} von diesem Tag entfernt', '{title}: removed {count} from this day'],
    undo: ['Rückgängig', 'Undo'],
  });

  const live = useHabits();
  const minute = useMinutes();
  const store = items('habits');
  const today = $derived(isoDay(new Date(minute.ms)));
  const week = $derived(weekOf(new Date(minute.ms), text(widget, 'weekStart') === 'sunday'));
  const letters = $derived(week.map((day) => formatDate(day, { weekday: 'narrow' })));
  const habits = $derived(sortHabits(live.value).filter((habit) => habit.id !== WATER || flag(widget, 'water')));
  const finished = $derived(habits.filter((habit) => isDone(habit, today)).length);
  let draft = $state('');

  const click = (habit: Habit, day: string) => void attempt(async () => {
    const before = countOn(habit, day);
    await changeDay(habit.id, day, clicked);
    // One click must not lose a whole day of counting.
    if (habit.goal > 1 && isDone(habit, day)) {
      toast(t('cleared', { title: habit.title, count: before }), { action: { label: t('undo'), run: () => void attempt(() => changeDay(habit.id, day, () => before)) } });
    }
  });
  const add = (title: string) => void attempt(() => store.save({ title }));
  const edit = () => void attempt(() => call('open_hub', { page: 'focus', tab: 'habits' }));
</script>

<div class="habits">
  <Head title={t('title')} note={habits.length ? t('today', { done: finished, all: habits.length }) : ''}>
    {#if habits.length}<IconButton size={28} label={t('edit')} onclick={edit}><SlidersHorizontal /></IconButton>{/if}
  </Head>
  {#if live.status === 'error'}
    <Hint icon={CalendarCheck} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
  {:else if habits.length}
    <ul>
      {#each habits as habit (habit.id)}
        {const Icon = $derived(glyphIcon(habit.icon))}
        {const days = $derived(streak(habit, today))}
        <li style={toneOf(habit.color)}>
          <span class="glyph" aria-hidden="true"><Icon /></span>
          <span class="name" title={habit.title}>{habit.title}</span>
          {#if flag(widget, 'streak') && days > 1}<span class="streak" title={t('row', { n: days })}><Flame aria-hidden="true" />{days}</span>{/if}
          <div class="week">
            {#each week as day, i (i)}
              <div class={{ other: isoDay(day) !== today }}><HabitDay {habit} {day} {today} text={letters[i]} onclick={() => click(habit, isoDay(day))} /></div>
            {/each}
          </div>
        </li>
      {/each}
    </ul>
  {:else if live.status === 'ready'}
    <Hint icon={CalendarCheck} text={t('empty')} />
    <AddLine bind:value={draft} label={t('new')} placeholder={t('add')} onadd={add} />
  {/if}
</div>

<style>
  .habits { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 12px; padding: var(--pad); }
  ul { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: clamp(8px, 4.5cqh, 18px); margin: 0 -4px; padding: 0 4px 10px; list-style: none; overflow-y: auto; mask: linear-gradient(#000 calc(100% - 10px), transparent); }
  li { flex: none; display: grid; grid-template: 'glyph name streak' auto 'week week week' auto / auto minmax(0, 1fr) auto; align-items: center; gap: 7px 9px; }
  .glyph { grid-area: glyph; display: grid; color: color-mix(in srgb, var(--tone) 80%, var(--text)); }
  .glyph :global(svg) { width: 17px; height: 17px; stroke-width: 2.2; }
  .name { grid-area: name; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .streak { grid-area: streak; display: flex; align-items: center; gap: 3px; color: var(--muted); font-size: 12.5px; font-weight: 650; font-variant-numeric: tabular-nums; }
  .streak :global(svg) { width: 14px; height: 14px; color: var(--tone); }
  .week { grid-area: week; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: clamp(4px, 2cqw, 8px); --round: 9px; }
  .week > div { height: clamp(26px, 9cqw, 34px); }

  /* Too small for a week: only today. */
  @container (max-width: 219px) or ((max-width: 329px) and (max-height: 199px)) {
    li { grid-template: 'glyph name week' auto / auto minmax(0, 1fr) auto; min-height: 30px; }
    .other, .streak { display: none; }
    .week { display: block; width: 30px; --round: 50%; }
    .week > div { height: 30px; }
  }
  @container (max-width: 139px) {
    .name { visibility: hidden; }
    .habits:has(ul) > :global(header) { display: none; }
  }
  @container (min-width: 440px) {
    li { grid-template: 'glyph name streak week' auto / auto minmax(0, 1fr) auto auto; }
    .streak { min-width: 40px; }
    .week { grid-template-columns: repeat(7, auto); }
    .week > div { width: clamp(30px, 6.4cqw, 44px); height: clamp(30px, 6.4cqw, 44px); }
  }
  @container (min-width: 330px) and (max-height: 219px) {
    li { grid-template: 'glyph name week' auto / auto minmax(0, 1fr) auto; }
    .streak { display: none; }
    .week { grid-template-columns: repeat(7, auto); gap: 4px; }
    .week > div { width: 26px; height: 26px; }
  }
  /* The line for the first habit needs the room more than the title. */
  @container (max-height: 105px) { .habits > :global(header) { display: none; } }
  @container (max-height: 150px) {
    .habits:has(ul) > :global(header) { display: none; }
    ul { gap: 6px; }
  }
  /* The word is longer than the free room beside the numbers. */
  @container (max-width: 270px) { .habits > :global(header > span) { display: none; } }
</style>
