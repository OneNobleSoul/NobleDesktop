<script lang="ts">
  import CalendarCheck from '@lucide/svelte/icons/calendar-check-2';
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { items } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Habit } from '$lib/types';
  import { MAX_GOAL, sortHabits, toneOf, WATER } from '$lib/widgets/data/habits';
  import { useHabits } from '$lib/widgets/data/sources';
  import { glyphIcon } from '$lib/widgets/parts/glyphs';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';
  import Sortable from '../../parts/Sortable.svelte';
  import Stepper from '../../parts/Stepper.svelte';
  import HabitLook from './HabitLook.svelte';
  import HabitWeeks from './HabitWeeks.svelte';

  const t = translator({
    title: ['Deine Gewohnheiten', 'Your habits'],
    hint: ['Abhaken kannst du sie unten oder im Widget „Gewohnheiten“ auf dem Desktop.', 'Check them off below or in the “Habits” widget on the desktop.'],
    new: ['Neue Gewohnheit', 'New habit'],
    placeholder: ['Zum Beispiel: Abends eine Seite lesen', 'For example: read a page in the evening'],
    add: ['Anlegen', 'Create'],
    empty: ['Noch keine Gewohnheiten', 'No habits yet'],
    emptyText: ['Was du oben eintippst, landet hier. Fang ruhig mit einer einzigen an.', 'What you type above ends up here. Starting with a single one is fine.'],
    failed: ['Die Gewohnheiten lassen sich nicht laden: {error}', 'The habits cannot be loaded: {error}'],
    retry: ['Noch einmal', 'Try again'],
    name: ['Name von {title}', 'Name of {title}'],
    look: ['Symbol und Farbe von {title} ändern', 'Change symbol and colour of {title}'],
    goal: ['Ziel pro Tag für {title}', 'Goal per day for {title}'],
    perDay: ['mal am Tag', 'times a day'],
    water: ['Zählt das Widget „Wasser“ mit.', 'The “Water” widget counts this one.'],
    remove: ['{title} löschen', 'Delete {title}'],
    removed: ['„{title}“ gelöscht', '“{title}” deleted'],
    undo: ['Rückgängig', 'Undo'],
  });
  const MAX_TITLE = 80;

  const store = items('habits');
  const live = useHabits();
  const habits = $derived(sortHabits(live.value));
  let draft = $state('');
  let styled = $state<string>();
  const changing = $derived(habits.find((h) => h.id === styled));

  async function add(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    const title = draft.trim();
    if (title && (await attempt(() => store.save({ title, order: (habits.at(-1)?.order ?? 0) + 1 })))) draft = '';
  }
  // Only what changed, so that a click on a widget in the meantime is not lost.
  const save = (id: string, part: Partial<Habit>) => void attempt(() => store.save({ id, ...part }));
  function rename(habit: Habit, input: HTMLInputElement): void {
    const title = input.value.trim();
    if (title && title !== habit.title) save(habit.id, { title });
    else input.value = habit.title;
  }
  const move = (list: Habit[]) => void attempt(async () => {
    for (const [i, { id, order }] of list.entries()) if (order !== i + 1) await store.save({ id, order: i + 1 });
  });
  async function remove(habit: Habit): Promise<void> {
    const copy = $state.snapshot(habit);
    if (!(await attempt(() => store.remove(habit.id).then(() => true)))) return;
    toast(t('removed', { title: habit.title }), { action: { label: t('undo'), run: () => void attempt(() => store.save(copy)) } });
  }
</script>

<Section title={t('title')} hint={t('hint')} id="habits">
  <form onsubmit={add}>
    <TextField bind:value={draft} label={t('new')} placeholder={t('placeholder')} maxlength={MAX_TITLE} />
    <Button type="submit" variant="primary" disabled={!draft.trim()}><Plus />{t('add')}</Button>
  </form>
  {#if live.status === 'error'}
    <p role="alert">{t('failed', { error: live.error })}</p>
    <Button onclick={live.reload}>{t('retry')}</Button>
  {:else if habits.length}
    <Sortable items={habits} label={t('title')} name={(habit) => habit.title} onmove={move}>
      {#snippet row(habit)}
        {const Icon = $derived(glyphIcon(habit.icon))}
        <button type="button" class="look" style={toneOf(habit.color)} aria-label={t('look', { title: habit.title })} title={t('look', { title: habit.title })} onclick={() => (styled = habit.id)}><Icon /></button>
        <div class="name">
          <input value={habit.title} maxlength={MAX_TITLE} spellcheck="false" autocomplete="off" aria-label={t('name', { title: habit.title })} onchange={(e) => rename(habit, e.currentTarget)} onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
          {#if habit.id === WATER}<small>{t('water')}</small>{/if}
        </div>
        <Stepper label={t('goal', { title: habit.title })} value={habit.goal} min={1} max={MAX_GOAL} onchange={(goal) => save(habit.id, { goal })} />
        <span class="unit" aria-hidden="true">{t('perDay')}</span>
        <IconButton label={t('remove', { title: habit.title })} onclick={() => void remove(habit)}><X /></IconButton>
      {/snippet}
    </Sortable>
  {:else if live.status === 'ready'}
    <Empty icon={CalendarCheck} title={t('empty')} text={t('emptyText')} />
  {/if}
</Section>

{#if habits.length}<HabitWeeks {habits} />{/if}
{#if changing}<HabitLook habit={changing} onchange={(part) => save(changing.id, part)} onclose={() => (styled = undefined)} />{/if}

<style>
  form { display: flex; gap: 8px; max-width: 760px; }
  form :global(.field) { flex: 1; }
  form :global(input), form :global(.btn) { height: 44px; font-size: 15px; }
  p { color: var(--bad); }
  .look { flex: none; display: grid; place-items: center; width: 38px; height: 38px; padding: 0; border: 0; border-radius: 12px; background: color-mix(in srgb, var(--tone) 20%, transparent); color: color-mix(in srgb, var(--tone) 80%, var(--text)); transition: background 0.15s; }
  .look:hover { background: color-mix(in srgb, var(--tone) 34%, transparent); }
  .look :global(svg) { width: 20px; height: 20px; }
  .name { flex: 1; min-width: 0; display: grid; padding: 6px 0; }
  .name input { width: 100%; min-width: 0; height: 32px; margin-left: -9px; padding: 0 8px; border: 1px solid transparent; border-radius: 8px; background: transparent; font-weight: 600; font-size: 15px; text-overflow: ellipsis; }
  .name input:hover { background: var(--hover); }
  .name input:focus { outline: none; border-color: var(--accent); background: rgb(var(--bg-rgb) / 0.35); }
  small { color: var(--muted); font-size: 12.5px; }
  .unit { margin-left: -4px; color: var(--muted); font-size: 13px; white-space: nowrap; }
</style>
