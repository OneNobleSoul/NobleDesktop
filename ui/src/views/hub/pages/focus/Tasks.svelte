<script lang="ts">
  import CalendarClock from '@lucide/svelte/icons/calendar-clock';
  import Crosshair from '@lucide/svelte/icons/crosshair';
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import IconButton from '$lib/components/IconButton.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { items } from '$lib/ipc';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import type { Task } from '$lib/types';
  import { addDays, isoDay } from '$lib/widgets/data/calendar';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import { useTasks } from '$lib/widgets/data/sources';
  import Check from '../../parts/Check.svelte';
  import { todaysTasks, upcomingTasks } from './tasks';

  /** `onfocus` takes a task over as the subject of the next session. */
  interface Props { onfocus?: (title: string) => void }
  let { onfocus }: Props = $props();

  const t = translator({
    title: ['Heute', 'Today'], later: ['Später', 'Later'],
    add: ['Neue Aufgabe', 'New task'],
    empty: ['Nichts offen. Schreib oben auf, was heute zählt.', 'Nothing open. Write down above what counts today.'],
    focus: ['Darauf konzentrieren', 'Focus on this'],
    tomorrow: ['Auf morgen verschieben', 'Move to tomorrow'],
    remove: ['Löschen', 'Delete'], removed: ['Aufgabe gelöscht', 'Task deleted'], undo: ['Rückgängig', 'Undo'],
    failed: ['Die Aufgaben lassen sich nicht laden: {error}', 'The tasks cannot be loaded: {error}'],
  });

  const store = items('tasks');
  const tasks = useTasks();
  const clock = useMinutes();
  let draft = $state('');
  const day = $derived(new Date(clock.ms));
  const today = $derived(isoDay(day));
  const list = $derived(todaysTasks(tasks.value, today, new Date(day.getFullYear(), day.getMonth(), day.getDate()).getTime()));
  const later = $derived(upcomingTasks(tasks.value, today));

  function add(e: SubmitEvent): void {
    e.preventDefault();
    const title = draft.trim();
    if (!title) return;
    draft = '';
    const order = Math.max(0, ...tasks.value.map((x) => x.order)) + 1;
    void attempt(() => store.save({ title, due: today, order }));
  }
  const save = (task: Task, part: Partial<Task>) => void attempt(() => store.save({ ...$state.snapshot(task), ...part }));
  async function remove(task: Task): Promise<void> {
    const copy = $state.snapshot(task);
    if (!(await attempt(() => store.remove(task.id).then(() => true)))) return;
    toast(t('removed'), { action: { label: t('undo'), run: () => void attempt(() => store.save(copy)) } });
  }
</script>

{#snippet line(task: Task)}
  <li class={{ done: task.done }}>
    <Check checked={task.done} label={task.title} onchange={(done) => save(task, { done, doneAt: done ? Date.now() : 0 })} />
    <span class="selectable">{task.title}{#if task.due > today}<small>{formatDate(new Date(`${task.due}T12:00`), { weekday: 'short', day: 'numeric', month: 'short' })}</small>{/if}</span>
    <div>
      {#if onfocus && !task.done}<IconButton size={28} label={t('focus')} onclick={() => onfocus(task.title)}><Crosshair /></IconButton>{/if}
      {#if !task.done && task.due <= today}<IconButton size={28} label={t('tomorrow')} onclick={() => save(task, { due: isoDay(addDays(day, 1)) })}><CalendarClock /></IconButton>{/if}
      <IconButton size={28} label={t('remove')} onclick={() => void remove(task)}><X /></IconButton>
    </div>
  </li>
{/snippet}

<section aria-label={t('title')}>
  <h2>{t('title')}</h2>
  <form onsubmit={add}>
    <TextField bind:value={draft} label={t('add')} placeholder={t('add')} maxlength={200} />
    <IconButton label={t('add')} type="submit" size={34} disabled={!draft.trim()}><Plus /></IconButton>
  </form>
  {#if tasks.status === 'error'}
    <p role="alert">{t('failed', { error: tasks.error })}</p>
  {:else if list.length}
    <ul>{#each list as task (task.id)}{@render line(task)}{/each}</ul>
  {:else if tasks.status === 'ready'}
    <p>{t('empty')}</p>
  {/if}
  {#if later.length}
    <h3>{t('later')}</h3>
    <ul>{#each later as task (task.id)}{@render line(task)}{/each}</ul>
  {/if}
</section>

<style>
  section { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; }
  h2 { font: 680 22px/34px var(--font-display); }
  h3 { margin-top: 14px; font-weight: 600; color: var(--muted); }
  form { display: flex; gap: 6px; }
  form :global(.field) { flex: 1; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 12px; min-height: 42px; }
  li > span { flex: 1; min-width: 0; font-weight: 550; overflow-wrap: anywhere; }
  small { margin-left: 8px; color: var(--muted); font-size: 12.5px; }
  li div { display: flex; opacity: 0; transition: opacity 0.15s; }
  li:hover div, li:focus-within div { opacity: 1; }
  .done > span { color: var(--muted); text-decoration: line-through; }
  p { color: var(--muted); text-wrap: pretty; }
</style>
