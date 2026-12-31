<script module lang="ts">
  /** Half typed tasks by widget. The panel of the island closes while someone looks something up. */
  const drafts = $state<Record<string, string>>({});
</script>

<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import GripVertical from '@lucide/svelte/icons/grip-vertical';
  import ListChecks from '@lucide/svelte/icons/list-checks';
  import X from '@lucide/svelte/icons/x';
  import { attempt, toast } from '../../components/toast.svelte';
  import { items } from '../../ipc';
  import { translator } from '../../state/i18n.svelte';
  import type { Task } from '../../types';
  import { flag, text } from '../config';
  import { dayName, isoDay, parseDay } from '../data/calendar';
  import { languageTag } from '../data/language';
  import { useMinutes } from '../data/now.svelte';
  import { reorder, sortTasks } from '../data/order';
  import { useTasks } from '../data/sources';
  import AddLine from '../parts/AddLine.svelte';
  import Head from '../parts/Head.svelte';
  import Hint from '../parts/Hint.svelte';
  import { sortable } from '../parts/sortable';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    tasks: ['Aufgaben', 'Tasks'],
    today: ['Heute', 'Today'],
    open: ['{n} offen', '{n} open'],
    empty: ['Nichts offen. Genieß die Ruhe.', 'Nothing open. Enjoy the calm.'],
    failed: ['Die Aufgaben konnten nicht geladen werden.', 'The tasks could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
    add: ['Neue Aufgabe', 'New task'],
    done: ['{title} erledigt', '{title} completed'],
    move: ['{title} verschieben, mit Pfeiltasten', 'Move {title}, use the arrow keys'],
    remove: ['{title} löschen', 'Delete {title}'],
    removed: ['Aufgabe gelöscht', 'Task deleted'],
    undo: ['Rückgängig', 'Undo'],
  });

  const live = useTasks();
  const minute = useMinutes();
  const store = items('tasks');
  const today = $derived(isoDay(new Date(minute.ms)));
  const onlyToday = $derived(text(widget, 'show') === 'today');
  const visible = $derived(
    sortTasks(live.value).filter((x) => (flag(widget, 'done') || !x.done) && (!onlyToday || (x.due !== '' && x.due <= today && (!x.done || x.due === today)))),
  );
  const open = $derived(visible.filter((x) => !x.done));

  const due = (task: Task): string => {
    const day = parseDay(task.due);
    return !day || (onlyToday && task.due === today) ? '' : dayName(day, parseDay(today)!, languageTag());
  };
  const add = (title: string) => {
    const order = Math.max(0, ...live.value.map((x) => x.order)) + 1;
    void attempt(() => store.save({ title, order, due: onlyToday ? today : '' }));
  };
  const check = (task: Task) => void attempt(() => store.save({ id: task.id, done: !task.done, doneAt: task.done ? 0 : Date.now() }));
  const move = (from: number, to: number) => {
    void attempt(async () => {
      for (const change of reorder(open, from, to)) await store.save(change);
    });
  };
  async function remove({ id, ...rest }: Task): Promise<void> {
    await attempt(async () => {
      await store.remove(id);
      toast(t('removed'), { action: { label: t('undo'), run: () => void attempt(() => store.save(rest)) } });
    });
  }
</script>

<div class="tasks">
  <Head title={onlyToday ? t('today') : t('tasks')} note={open.length ? t('open', { n: open.length }) : ''} />
  {#if live.status === 'error'}
    <Hint icon={ListChecks} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
  {:else if !visible.length && live.status === 'ready'}
    <Hint icon={ListChecks} text={t('empty')} />
  {:else}
    <ul {@attach sortable({ handle: '.grip', onmove: move })}>
      {#each visible as task, i (task.id)}
        <li class={{ done: task.done }} data-sort={task.done ? undefined : ''}>
          <button type="button" class="box" role="checkbox" aria-checked={task.done} aria-label={t('done', { title: task.title })} onclick={() => check(task)}><Check /></button>
          <span class="title" title={task.title}>{task.title}</span>
          {#if !task.done && due(task)}<span class={['due', { late: task.due < today }]}>{due(task)}</span>{/if}
          <span class="tools">
            <button type="button" aria-label={t('remove', { title: task.title })} title={t('remove', { title: task.title })} onclick={() => remove(task)}><X /></button>
            {#if !task.done}
              <button type="button" class="grip" aria-label={t('move', { title: task.title })}
                onkeydown={(e) => { const step = e.key === 'ArrowUp' ? -1 : e.key === 'ArrowDown' ? 1 : 0; if (step) { e.preventDefault(); move(i, i + step); } }}><GripVertical /></button>
            {/if}
          </span>
        </li>
      {/each}
    </ul>
  {/if}
  <AddLine bind:value={() => drafts[widget.id] ?? '', (text) => (drafts[widget.id] = text)} label={t('add')} placeholder={t('add')} onadd={add} />
</div>

<style>
  .tasks { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 10px; padding: var(--pad); }
  ul { flex: 1; min-height: 0; margin: 0 -8px; padding: 0 0 14px; list-style: none; overflow-y: auto; mask: linear-gradient(#000 calc(100% - 14px), transparent); }
  li { position: relative; display: flex; align-items: center; gap: 10px; min-height: 34px; padding: 4px 8px; border-radius: 9px; }
  li:hover, li:focus-within { background: var(--hover); }
  .box { flex: none; display: grid; place-items: center; width: 20px; height: 20px; padding: 0; border: 0; border-radius: 50%; background: none; box-shadow: inset 0 0 0 1.75px rgb(var(--text-rgb) / 0.45); color: transparent; transition: background 0.15s, box-shadow 0.15s; }
  .box :global(svg) { width: 13px; height: 13px; stroke-width: 3.2; transform: scale(0.4); transition: transform 0.2s var(--ease); }
  .box:hover { box-shadow: inset 0 0 0 1.75px var(--accent); }
  .done .box { background: var(--accent); box-shadow: none; color: var(--on-accent); }
  .done .box :global(svg) { transform: none; }
  .title { flex: 1; min-width: 0; line-height: 1.3; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow-wrap: anywhere; }
  .done .title { color: var(--muted); text-decoration: line-through; text-decoration-color: rgb(var(--text-rgb) / 0.35); }
  .due { flex: none; font-size: 12.5px; color: var(--muted); }
  .late { color: var(--accent); font-weight: 650; }
  .tools { position: absolute; right: 4px; display: flex; opacity: 0; background: color-mix(in srgb, var(--surface) 88%, var(--text)); border-radius: 8px; }
  li:hover .tools, li:focus-within .tools { opacity: 1; }
  .tools button { display: grid; place-items: center; width: 26px; height: 26px; padding: 0; border: 0; border-radius: 8px; background: none; color: var(--muted); }
  .tools button:hover { color: var(--text); background: var(--hover); }
  .tools :global(svg) { width: 15px; height: 15px; }
  .grip { cursor: grab; touch-action: none; }
  @container (max-height: 180px) { .tasks { gap: 6px; } }
</style>
