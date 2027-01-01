<script lang="ts">
  // One day of a habit. The fill shows how much of the goal is reached.
  import { formatDate, translator } from '../../state/i18n.svelte';
  import type { Habit } from '../../types';
  import { isoDay } from '../data/calendar';
  import { countOn, isDone } from '../data/habits';

  interface Props { habit: Habit; day: Date; today: string; /** Shown inside. */ text?: string; onclick: () => void }
  let { habit, day, today, text = '', onclick }: Props = $props();
  const t = translator({
    label: ['{title}, {day}', '{title}, {day}'],
    count: ['{title}, {day}: {count} von {goal}', '{title}, {day}: {count} of {goal}'],
  });
  const iso = $derived(isoDay(day));
  const count = $derived(countOn(habit, iso));
  const done = $derived(isDone(habit, iso));
  const share = $derived(Math.min(1, count / Math.max(1, habit.goal)));
  const label = $derived(t(habit.goal > 1 ? 'count' : 'label', { title: habit.title, day: formatDate(day, { weekday: 'long', day: 'numeric', month: 'long' }), count, goal: habit.goal }));
</script>

<button type="button" class={{ started: count > 0, done, today: iso === today }} style:--share={share} aria-label={label} title={label} aria-pressed={done} aria-current={iso === today ? 'date' : undefined} disabled={iso > today} {onclick}>
  <i></i><span>{text}</span>
</button>

<style>
  /* Shape and size come from the parent through --cell and --round. */
  button { position: relative; display: grid; place-items: center; width: var(--cell, 100%); height: var(--cell, 100%); min-width: 0; padding: 0; border: 0; border-radius: var(--round, 30%); background: rgb(var(--text-rgb) / 0.09); color: var(--muted); font: 650 max(11px, var(--letter, 12px))/1 var(--font); overflow: hidden; transition: background 0.15s, color 0.15s; }
  i { position: absolute; inset: 0; background: var(--tone); transform: scaleY(var(--share)); transform-origin: bottom; opacity: 0.5; transition: transform 0.35s cubic-bezier(0.3, 0, 0.1, 1), opacity 0.2s; }
  span { position: relative; }
  button:hover { background: rgb(var(--text-rgb) / 0.17); }
  .today { box-shadow: inset 0 0 0 2px var(--tone); color: var(--text); }
  .started { color: var(--text); }
  .done { color: var(--on-tone); }
  .done i { opacity: 1; }
  button:active { scale: 0.93; }
  button:disabled { background: rgb(var(--text-rgb) / 0.045); opacity: 0.75; }
</style>
