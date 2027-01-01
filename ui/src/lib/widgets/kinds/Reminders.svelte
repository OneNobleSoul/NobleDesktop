<script lang="ts">
  import Bell from '@lucide/svelte/icons/bell';
  import Repeat from '@lucide/svelte/icons/repeat';
  import X from '@lucide/svelte/icons/x';
  import { attempt } from '../../components/toast.svelte';
  import { items } from '../../ipc';
  import { enabled } from '../../state/app.svelte';
  import { formatDate, translator } from '../../state/i18n.svelte';
  import type { Repeat as RepeatKind } from '../../types';
  import { dayName, relativeTime } from '../data/calendar';
  import { languageTag } from '../data/language';
  import { useMinutes } from '../data/now.svelte';
  import { localIso, parseQuickReminder } from '../data/quickReminder';
  import { useReminders } from '../data/sources';
  import AddLine from '../parts/AddLine.svelte';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import type { WidgetProps } from '../registry';

  let {}: WidgetProps = $props();
  const t = translator({
    off: ['Erinnerungen sind ausgeschaltet.', 'Reminders are switched off.'],
    empty: ['Keine Erinnerungen geplant.', 'No reminders planned.'],
    failed: ['Die Erinnerungen konnten nicht geladen werden.', 'The reminders could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
    add: ['Neue Erinnerung', 'New reminder'],
    example: ['15:30 Zahnarzt', '15:30 dentist'],
    time: ['Wann? Zum Beispiel „15:30“ oder „in 20 min“.', 'When? For example “15:30” or “in 20 min”.'],
    text: ['Woran soll ich dich erinnern?', 'What should I remind you of?'],
    remove: ['{title} löschen', 'Delete {title}'],
    daily: ['täglich', 'daily'],
    weekdays: ['werktags', 'on weekdays'],
    weekly: ['wöchentlich', 'weekly'],
    monthly: ['monatlich', 'monthly'],
  });

  const live = useReminders(() => enabled('reminders'));
  const minute = useMinutes();
  const store = items('reminders');
  const now = $derived(new Date(minute.ms));
  const clock = (d: Date) => formatDate(d, { hour: '2-digit', minute: '2-digit' });
  const upcoming = $derived(
    live.value.filter((r) => r.enabled).map((r) => ({ ...r, date: new Date(r.at) })).filter((r) => !Number.isNaN(r.date.getTime())).sort((a, b) => a.date.getTime() - b.date.getTime()),
  );
  const next = $derived(upcoming[0]);
  const repeatName = (repeat: RepeatKind): string => (repeat === 'none' ? '' : t(repeat));

  let draft = $state('');
  let asked = $state(false);
  const parsed = $derived(parseQuickReminder(draft, now));
  const reading = $derived.by(() => {
    if (!draft.trim()) return '';
    if (!parsed.ok) return asked || parsed.missing === 'text' ? t(parsed.missing) : '';
    const { at, repeat } = parsed.value;
    return [dayName(at, now, languageTag()), clock(at), repeatName(repeat)].filter(Boolean).join(', ');
  });

  function add(input: string): boolean {
    const result = parseQuickReminder(input, new Date());
    asked = !result.ok;
    if (!result.ok) return false;
    const { text, at, repeat } = result.value;
    void attempt(() => store.save({ text, at: localIso(at), repeat, enabled: true }));
    return true;
  }
  const remove = (id: string) => void attempt(() => store.remove(id));
</script>

<ModuleGate module="reminders" icon={Bell} off={t('off')}>
  <div class="reminders">
    {#if live.status === 'error'}
      <Hint icon={Bell} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
    {:else if next}
      <section class="next">
        <p class="when">{clock(next.date)}</p>
        <div class="what">
          <b title={next.text}>{next.text}</b>
          <span>{relativeTime(next.date.getTime() - now.getTime(), languageTag())}</span>
        </div>
        <button type="button" class="remove" aria-label={t('remove', { title: next.text })} title={t('remove', { title: next.text })} onclick={() => remove(next.id)}><X /></button>
      </section>
      <ul>
        {#each upcoming.slice(1) as r (r.id)}
          <li>
            <time datetime={r.at}>{clock(r.date)}</time>
            <span class="text" title={r.text}>{r.text}</span>
            {#if r.repeat !== 'none'}<i title={repeatName(r.repeat)}><Repeat aria-label={repeatName(r.repeat)} /></i>{/if}
            <span class="day">{dayName(r.date, now, languageTag())}</span>
            <button type="button" class="remove" aria-label={t('remove', { title: r.text })} title={t('remove', { title: r.text })} onclick={() => remove(r.id)}><X /></button>
          </li>
        {/each}
      </ul>
    {:else if live.status === 'ready'}
      <Hint icon={Bell} text={t('empty')} />
    {:else}
      <div class="fill"></div>
    {/if}
    <div class="new">
      <AddLine bind:value={draft} label={t('add')} placeholder={t('example')} onadd={add} />
      {#if reading}<p class={{ missing: !parsed.ok }} role="status">{reading}</p>{/if}
    </div>
  </div>
</ModuleGate>

<style>
  .reminders { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 10px; padding: var(--pad); }
  .fill { flex: 1; }
  .next { flex: none; position: relative; display: flex; align-items: center; gap: 14px; }
  .when { font: 640 clamp(34px, 14cqw, 52px)/0.95 var(--font-display); letter-spacing: -0.045em; font-variant-numeric: tabular-nums; }
  .what { flex: 1; min-width: 0; display: grid; line-height: 1.3; }
  .what b { font-weight: 650; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; }
  .what span { color: var(--accent); font-size: 13px; }
  ul { flex: 1; min-height: 0; margin: 0 -8px; padding: 0 0 14px; list-style: none; overflow-y: auto; mask: linear-gradient(#000 calc(100% - 14px), transparent); }
  li { position: relative; display: flex; align-items: center; gap: 10px; min-height: 32px; padding: 3px 8px; border-radius: 9px; }
  li:hover, li:focus-within { background: var(--hover); }
  time { flex: none; min-width: 3em; font-weight: 600; font-variant-numeric: tabular-nums; }
  .text { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .day { flex: none; font-size: 12.5px; color: var(--muted); }
  i { display: grid; color: var(--muted); }
  i :global(svg) { width: 13px; height: 13px; }
  .remove { position: absolute; right: 4px; display: grid; place-items: center; width: 26px; height: 26px; padding: 0; border: 0; border-radius: 8px; background: color-mix(in srgb, var(--surface) 88%, var(--text)); color: var(--muted); opacity: 0; }
  .remove :global(svg) { width: 15px; height: 15px; }
  .next .remove { right: -4px; top: -4px; }
  .remove:hover { color: var(--text); }
  :is(li, .next):hover .remove, .remove:focus-visible { opacity: 1; }
  .new { flex: none; margin-top: auto; display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; }
  .new p { padding-left: 12px; font-size: 13px; color: var(--accent); }
  .new .missing { color: var(--muted); }
  @container (max-height: 160px) { ul { display: none; } }
</style>
