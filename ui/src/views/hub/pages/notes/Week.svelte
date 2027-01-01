<script lang="ts">
  import Bell from '@lucide/svelte/icons/bell';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import Plus from '@lucide/svelte/icons/plus';
  import { tick, untrack } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { items } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { formatDate, locale, translator } from '$lib/state/i18n.svelte';
  import type { Appointment, Note } from '$lib/types';
  import { partOf } from '$lib/widgets/data/appointments';
  import { isoDay, isoWeek, parseDay } from '$lib/widgets/data/calendar';
  import { join } from '$lib/widgets/data/join';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import { useNotes, useReminders, useTasks } from '$lib/widgets/data/sources';
  import { useAppointments } from '$lib/widgets/data/useAppointments.svelte';
  import Check from '../../parts/Check.svelte';
  import { open } from '../../state/hub.svelte';
  import { autoCover } from './cover';
  import { PlanDrag } from './drag.svelte';
  import { noteTitle } from './list';
  import { nextCall, placed, planWeek, steered, withoutDay } from './plan';
  import PlanCard from './PlanCard.svelte';
  import PlanName from './PlanName.svelte';
  import { Plans } from './plans.svelte';
  import { mondayOf, moveDay } from './week';

  interface Props {
    /** Null stands for this week. */
    monday: string | null;
    onopen: (id: string) => void;
  }
  let { monday = $bindable(), onopen }: Props = $props();

  const t = translator({
    range: ['{from} bis {to}', '{from} to {to}'], number: ['KW {n}', 'Week {n}'],
    previous: ['Vorige Woche', 'Previous week'], next: ['Nächste Woche', 'Next week'], current: ['Diese Woche', 'This week'],
    today: ['{day}, heute', '{day}, today'], add: ['Plan für {day} anlegen', 'Add a plan for {day}'],
    loose: ['Ohne Tag', 'No day'], addLoose: ['Plan ohne Tag anlegen', 'Add a plan without a day'],
    looseEmpty: ['Hier sammeln sich Ideen, die noch keinen Tag haben.', 'Ideas that have no day yet gather here.'],
    how: ['Verschieben: mit der Maus ziehen oder Strg und eine Pfeiltaste drücken', 'To move a plan, drag it or press Ctrl and an arrow key'],
    free: ['Diese Woche ist noch frei', 'This week is still free'],
    freeText: ['Klick auf das Plus neben einem Tag oder doppelt in seine Spalte.', 'Click the plus next to a day or double-click its column.'],
    untitled: ['Ohne Titel', 'Untitled'],
    reminder: ['{time}, {text}. In den Erinnerungen öffnen', '{time}, {text}. Open in reminders'],
    until: ['bis {time}', 'until {time}'], nameless: ['Termin ohne Titel', 'Appointment without a title'],
    join: ['Beitreten', 'Join'], joinName: ['{title} beitreten mit {name}', 'Join {title} with {name}'],
    failed: ['Die Woche lässt sich nicht vollständig laden: {error}', 'The week cannot be loaded completely: {error}'],
  });

  const notes = useNotes();
  const tasks = useTasks();
  const reminders = useReminders(() => enabled('reminders'));
  const clock = useMinutes();
  const appointments = useAppointments(() => [start, moveDay(start, 7)]);
  const plans = new Plans();

  const today = $derived(isoDay(new Date(clock.ms)));
  const thisWeek = $derived(mondayOf(today));
  const start = $derived(monday ?? thisWeek);
  const all = $derived(plans.merge(notes.value));
  const days = $derived(planWeek(start, all, tasks.value, enabled('reminders') ? reminders.value : [], appointments.value));
  /** The one to join. When it began yesterday, the button is where one looks for it today. */
  const meeting = $derived(start === thisWeek ? nextCall(appointments.value, clock.ms) : undefined);
  const meetingDay = $derived(meeting && (meeting.start.slice(0, 10) > today ? meeting.start.slice(0, 10) : today));
  const loose = $derived(withoutDay(all));
  const free = $derived(notes.status === 'ready' && appointments.status !== 'loading' && days.every((d) => !d.notes.length && !d.appointments.length && !d.tasks.length && !d.reminders.length));
  const problem = $derived([notes, tasks, reminders, appointments].find((x) => x.status === 'error')?.error);

  const say = (day: string, options: Intl.DateTimeFormatOptions) => formatDate(parseDay(day)!, options);
  const long = (day: string) => say(day, { weekday: 'long', day: 'numeric', month: 'long' });
  const range = $derived.by(() => {
    const end = moveDay(start, 6);
    const year = end.slice(0, 4) === today.slice(0, 4) ? {} : ({ year: 'numeric' } as const);
    const number = Number(start.slice(8));
    const from = start.slice(0, 7) === end.slice(0, 7) ? (locale.current === 'de' ? `${number}.` : String(number)) : say(start, { day: 'numeric', month: 'long' });
    return t('range', { from, to: say(end, { day: 'numeric', month: 'long', ...year }) });
  });

  /** Place, time and end of an appointment for the tooltip. */
  function about({ title, place, allDay, start, end }: Appointment): string {
    const time = (at: string) => at.slice(11, 16);
    const [first, last] = [start.slice(0, 10), allDay ? moveDay(end.slice(0, 10), -1) : end.slice(0, 10)];
    const short = (day: string) => say(day, { day: 'numeric', month: 'long' });
    const from = [first === last ? '' : short(first), allDay ? '' : time(start)].filter(Boolean).join(', ');
    const to = [first === last ? '' : short(last), allDay ? '' : time(end)].filter(Boolean).join(', ');
    const when = !from || start === end ? from : t('range', { from, to });
    return [title || t('nameless'), when, place].filter(Boolean).join('\n');
  }

  let root = $state<HTMLElement>();
  let board = $state<HTMLElement>();
  /** New plan whose title is being written. */
  let naming = $state<string | null>(null);
  let news = $state('');
  let scrolled = $state(false);

  function turn(weeks: number): void {
    const next = moveDay(start, weeks * 7);
    monday = next === thisWeek ? null : next;
  }
  /** The keyboard stays with a plan that jumps to another column. */
  async function focusOn(id: string): Promise<void> {
    await tick();
    root?.querySelector<HTMLElement>(`[data-plan="${CSS.escape(id)}"]`)?.focus();
  }

  function move(id: string, day: string): void {
    const note = all.find((n) => n.id === id);
    if (!note || note.day === day) return;
    news = `${noteTitle(note) || t('untitled')}: ${day ? long(day) : t('loose')}`;
    void plans.change(note, placed(note, day));
  }
  function steer(note: Note, key: string): boolean {
    const day = steered(note.day, key, start === thisWeek ? today : start);
    if (day === null) return false;
    move(note.id, day);
    if (day && mondayOf(day) !== start) monday = mondayOf(day) === thisWeek ? null : mondayOf(day);
    void focusOn(note.id);
    return true;
  }
  const drag = new PlanDrag({ root: () => root, view: () => board, onturn: turn, ondrop: move });
  const dragged = $derived(drag.id === null ? undefined : all.find((n) => n.id === drag.id));

  async function create(day: string): Promise<void> {
    const id = crypto.randomUUID();
    const saved = await attempt(() => items('notes').save({ id, title: '', body: '', color: '', pinned: false, day, stage: 'idea', cover: autoCover(id) }));
    if (saved) naming = id;
  }
  function endNaming(id: string, typed: boolean): void {
    if (naming === id) naming = null;
    if (typed) void focusOn(id);
  }
  function discard({ id, day }: Note): void {
    naming = null;
    root?.querySelector<HTMLElement>(`[data-day="${day}"] h3 button`)?.focus();
    void attempt(() => items('notes').remove(id));
  }
  const doubled = (e: MouseEvent, day: string) => {
    if (!(e.target as HTMLElement).closest('article, button, li')) void create(day);
  };

  $effect(() => () => drag.cancel());
  // A narrow window shows only a part of the week, and today should be in it.
  $effect(() => {
    if (!board || untrack(() => drag.id !== null)) return;
    const column = board.querySelector<HTMLElement>(`[data-day="${start === thisWeek ? today : start}"]`);
    board.scrollLeft = column ? column.offsetLeft + column.offsetWidth - board.clientWidth + 20 : 0;
  });
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && drag.cancel()} />

{#snippet card(note: Note, flat: boolean)}
  {#snippet name()}<PlanName {note} onend={(typed) => endNaming(note.id, typed)} ondiscard={() => discard(note)} />{/snippet}
  <PlanCard
    {note} {flat} lifted={drag.id === note.id} name={naming === note.id ? name : undefined}
    onopen={() => onopen(note.id)} onstage={(stage) => void plans.change(note, { stage })} onpress={(e) => drag.press(e, note.id)} onsteer={(key) => steer(note, key)}
  />
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
  class={['week', { dragging: dragged }]} bind:this={root}
  onpointermove={(e) => drag.move(e)} onpointerup={(e) => drag.drop(e)} onpointercancel={() => drag.cancel()} onlostpointercapture={() => drag.cancel()} onclickcapture={(e) => drag.click(e)}
>
  <header>
    <h2>{range}<small>{t('number', { n: isoWeek(parseDay(start)!) })}</small></h2>
    {#if start !== thisWeek}<Button size="sm" onclick={() => (monday = null)}>{t('current')}</Button>{/if}
    <IconButton label={t('previous')} data-turn={-1} onclick={() => turn(-1)}><ChevronLeft /></IconButton>
    <IconButton label={t('next')} data-turn={1} onclick={() => turn(1)}><ChevronRight /></IconButton>
  </header>

  <div class={['board', { scrolled, blank: free }]} bind:this={board} onscroll={(e) => (scrolled = e.currentTarget.scrollTop > 0)}>
    {#if problem}<p role="alert">{t('failed', { error: problem })}</p>{/if}
    {#each days as { day, notes: plans, appointments: dates, tasks: due, reminders: bells } (day)}
      <section
        class={{ today: day === today, past: day < today, over: dragged && drag.over === day && dragged.day !== day }}
        data-day={day} aria-label={day === today ? t('today', { day: long(day) }) : long(day)} ondblclick={(e) => doubled(e, day)}
      >
        <h3>
          <span>{say(day, { weekday: 'short' })}</span><b>{Number(day.slice(8))}</b>
          <IconButton size={26} label={t('add', { day: long(day) })} onclick={() => void create(day)}><Plus /></IconButton>
        </h3>
        {#each plans as note (note.id)}{@render card(note, false)}{/each}
        {#if dates.length || due.length || bells.length}
          <ul>
            {#each dates as a (a.id)}
              {const { from, until } = $derived(partOf(a, day))}
              <li class={['date', { done: a.endAt <= clock.ms }]} style:--c={a.color} title={about(a)}>
                <span>{#if from || until}<time>{from || t('until', { time: until })}</time>{/if} {a.title || t('nameless')}</span>
                {#if a === meeting && day === meetingDay}<Button size="sm" variant="primary" title={a.joinHost} aria-label={t('joinName', { title: a.title || t('nameless'), name: a.joinName })} onclick={() => void join(a.id)}>{t('join')}</Button>{/if}
              </li>
            {/each}
            {#each bells as r (r.id)}
              <li class={{ done: !r.enabled }}>
                <button type="button" aria-label={t('reminder', { time: r.at.slice(11, 16), text: r.text })} title={r.text} onclick={() => open('focus', { tab: 'reminders' })}><Bell /><span><time>{r.at.slice(11, 16)}</time> {r.text}</span></button>
              </li>
            {/each}
            {#each due as task (task.id)}
              <li class={{ done: task.done }}>
                <Check checked={task.done} label={task.title} onchange={(done) => void attempt(() => items('tasks').save({ id: task.id, done, doneAt: done ? Date.now() : 0 }))} />
                <span title={task.title}>{task.title}</span>
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    {/each}
    {#if free}<div class="free"><strong>{t('free')}</strong>{t('freeText')}</div>{/if}
  </div>

  <section class={['loose', { over: dragged?.day && drag.over === '' }]} data-day="" aria-label={t('loose')}>
    <h3>{t('loose')}<IconButton size={26} label={t('addLoose')} onclick={() => void create('')}><Plus /></IconButton><small>{t('how')}</small></h3>
    <div onwheel={(e) => (e.currentTarget.scrollLeft += e.deltaY)}>
      {#each loose as note (note.id)}{@render card(note, true)}{:else}<p>{t('looseEmpty')}</p>{/each}
    </div>
  </section>

  {#if dragged && root}
    {const box = $derived(root.getBoundingClientRect())}
    <div class="ghost" style:translate="{drag.x - box.left}px {drag.y - box.top}px" inert><PlanCard note={dragged} onopen={() => {}} onstage={() => {}} onpress={() => {}} onsteer={() => false} /></div>
  {/if}
  <div class="news" role="status">{news}</div>
</div>

<style>
  .week { position: relative; display: grid; grid-template: auto minmax(0, 1fr) auto / minmax(0, 1fr); min-height: 0; overflow: hidden; }
  header { display: flex; align-items: center; gap: 4px; min-height: 60px; padding: 0 28px; }
  h2 { flex: 1; min-width: 0; font: 680 19px/1.25 var(--font-display); }
  h2 small { margin-left: 12px; color: var(--muted); font: 600 13px/1 var(--font); }
  header > :global(.btn) { margin-right: 6px; }

  .board { position: relative; display: grid; grid-template: auto minmax(max-content, 1fr) / repeat(7, minmax(124px, 1fr)); padding: 0 20px; overflow: auto; }
  .board > p { grid-column: 1 / -1; padding: 0 8px 12px; }
  .board section { grid-row: 2; display: flex; flex-direction: column; gap: 14px; padding: 0 8px 18px; border-radius: var(--r-tile); transition: background 0.15s; }
  .board section > :global(*) { flex: none; }
  h3 { display: flex; align-items: center; gap: 6px; color: var(--muted); font-size: 13px; font-weight: 600; }
  h3 > :global(.icon) { margin-left: auto; }
  .board h3 { position: sticky; top: 0; z-index: 1; height: 42px; margin: 0 -8px -8px; padding: 0 4px 0 8px; border-radius: var(--r-tile) var(--r-tile) 0 0; }
  .scrolled h3 { background: var(--tint, none), var(--surface); }
  b { color: var(--text); font: 680 18px/1 var(--font-display); font-variant-numeric: tabular-nums; }
  .past b { color: var(--muted); }
  .today, .over { --tint: linear-gradient(rgb(var(--accent-rgb) / 0.09) 0 0); background: var(--tint); }
  section.over { --tint: linear-gradient(rgb(var(--accent-rgb) / 0.17) 0 0); }
  /* The message in the empty week lies across the column of today. */
  .blank .today:not(.over) { background: none; }
  .blank .today h3 { background: var(--tint); }
  .today h3 { color: var(--text); }
  .today b { min-width: 28px; padding: 5px 6px; border-radius: 9px; background: var(--accent); color: var(--on-accent); font-size: 16px; text-align: center; }

  ul { display: grid; gap: 8px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: flex-start; gap: 7px; font-size: 12.5px; font-weight: 550; line-height: 1.35; }
  li span { display: -webkit-box; padding-top: 1px; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow-wrap: anywhere; hyphens: auto; }
  li > :global([role='checkbox']) { width: 18px; height: 18px; border-radius: 6px; }
  li button { display: flex; gap: 7px; width: 100%; padding: 0; border: 0; border-radius: 6px; background: transparent; text-align: left; }
  li button:hover span { text-decoration: underline; }
  li button :global(svg) { flex: none; width: 14px; height: 14px; margin: 2px; color: var(--accent); }
  time { color: var(--muted); font-variant-numeric: tabular-nums; }
  .date { position: relative; flex-wrap: wrap; padding-left: 10px; }
  .date::before { content: ''; position: absolute; inset: 2px auto 2px 0; width: 3px; border-radius: 2px; background: var(--c); }
  .date.done::before { opacity: 0.5; }
  .date time { display: block; }
  .done { color: var(--muted); }
  .done:not(.date) > span { text-decoration: line-through; }

  .free { position: absolute; inset: 40% 0 auto; display: grid; justify-self: center; gap: 4px; padding: 16px 24px; color: var(--muted); text-align: center; pointer-events: none; }
  .free strong { color: var(--text); font: 650 18px/1.3 var(--font-display); }

  .loose { min-width: 0; padding: 8px 28px 14px; box-shadow: inset 0 1px var(--line); transition: background 0.15s; }
  .loose h3 { height: 32px; color: var(--text); }
  .loose h3 > :global(.icon) { margin-left: 0; }
  .loose h3 small { margin-left: auto; overflow: hidden; color: var(--muted); font-size: 12.5px; font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
  .loose > div { display: flex; align-items: center; gap: 18px; min-height: 58px; padding: 4px 0; overflow-x: auto; }
  .loose > div > :global(*) { flex: none; }
  p { color: var(--muted); }

  .dragging { cursor: grabbing; }
  .ghost { position: absolute; top: -28px; left: -56px; z-index: 5; width: 132px; padding: 6px; border-radius: calc(var(--r-small) + 6px); background: var(--surface); box-shadow: 0 14px 34px rgb(0 0 0 / 0.35); rotate: 2deg; pointer-events: none; }
  .news { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
