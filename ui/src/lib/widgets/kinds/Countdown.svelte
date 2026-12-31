<script lang="ts">
  import Hourglass from '@lucide/svelte/icons/hourglass';
  import { formatDate, translator } from '../../state/i18n.svelte';
  import { text } from '../config';
  import { addDays, isoDay, parseDay, timeLeft } from '../data/calendar';
  import { useMinutes } from '../data/now.svelte';
  import { isPreview } from '../context';
  import Hint from '../parts/Hint.svelte';
  import { fit } from '../parts/fit';
  import type { WidgetProps } from '../registry';

  let { widget, onconfig }: WidgetProps = $props();
  const t = translator({
    pick: ['Worauf zählst du die Tage?', 'What are you counting down to?'],
    date: ['Datum wählen', 'Choose a date'],
    day: ['Tag', 'day'],
    days: ['Tage', 'days'],
    until: ['bis {title}', 'until {title}'],
    since: ['seit {title}', 'since {title}'],
    hours: ['Std.', 'h'],
    minutes: ['Min.', 'min'],
    today: ['Heute', 'Today'],
    sample: ['Sommerferien', 'Summer holidays'],
  });

  const preview = isPreview();
  const minute = useMinutes();
  const now = $derived(new Date(minute.ms));
  const chosen = $derived(parseDay(text(widget, 'date')));
  const target = $derived(chosen ?? (preview ? addDays(parseDay(isoDay(now))!, 42) : null));
  const left = $derived(target && timeLeft(target, now));
  /** Counting calendar days: tomorrow is one day away, even late in the evening. */
  const days = $derived(left && (left.past || !left.hours && !left.minutes ? left.days : left.days + 1));
  const isToday = $derived(target !== null && isoDay(target) === isoDay(now));
  const title = $derived(text(widget, 'title') || (preview && !chosen ? t('sample') : ''));
  const caption = $derived.by(() => {
    if (!target || !left) return '';
    const name = title || formatDate(target, { day: 'numeric', month: 'long', year: 'numeric' });
    return isToday ? title : t(left.past ? 'since' : 'until', { title: name });
  });
  const style = $derived(text(widget, 'style'));
  const MAX_DOTS = 100;
  const dots = $derived(Array.from({ length: Math.min(days ?? 0, MAX_DOTS) }, (_, i) => i));
  let picking = $state(false);
</script>

{#if !target || !left}
  <div class="setup">
    <Hint icon={Hourglass} text={t('pick')} action={picking ? undefined : { label: t('date'), run: () => (picking = true) }}>
      {#if picking}<input type="date" aria-label={t('date')} onchange={(e) => e.currentTarget.value && onconfig({ date: e.currentTarget.value })} />{/if}
    </Hint>
  </div>
{:else}
  <div class={['countdown', style]}>
    {#if isToday}
      <p class="big word" {@attach fit(t('today'))}>{t('today')}</p>
    {:else if style === 'units'}
      <div class="units">
        {#each [[left.days, left.days === 1 ? t('day') : t('days')], [left.hours, t('hours')], [left.minutes, t('minutes')]] as [value, unit], i (i)}
          <p><b>{value}</b><span>{unit}</span></p>
        {/each}
      </div>
    {:else}
      <p class="big" {@attach fit(`${days}.`)}><b>{days}</b><span>{days === 1 ? t('day') : t('days')}</span></p>
      {#if style === 'dots'}
        <div class="days" aria-hidden="true">{#each dots as i (i)}<i></i>{/each}</div>
      {/if}
    {/if}
    {#if caption}<p class="caption">{caption}</p>{/if}
  </div>
{/if}

<style>
  .setup { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .setup input { height: 32px; border: 1px solid var(--line); border-radius: 9px; padding: 0 10px; background: var(--quiet); }
  .countdown { position: absolute; inset: 0; padding: var(--pad); display: flex; flex-direction: column; justify-content: space-between; gap: 6px; }
  .big { display: flex; align-items: baseline; gap: 0.12em; font: 680 100px/0.82 var(--font-display); letter-spacing: -0.045em; font-size: min((100cqw - 2 * var(--pad) - 68px) / var(--em, 2), (100cqh - 2 * var(--pad) - 28px) / 0.86); font-variant-numeric: tabular-nums; }
  .big b { font-weight: inherit; margin-left: -0.03em; }
  .big span { font-size: clamp(14px, 0.18em, 24px); letter-spacing: 0; font-weight: 550; color: var(--accent); }
  .word { font-size: min((100cqw - 2 * var(--pad)) / var(--em, 3), (100cqh - 2 * var(--pad) - 28px) / 0.86); color: var(--accent); }
  .caption { font-size: clamp(13px, 9cqh, 20px); line-height: 1.25; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .units { display: flex; justify-content: space-between; gap: 3cqw; }
  .units p { display: grid; }
  .units b { font: 660 min(21cqw, 50cqh)/0.9 var(--font-display); letter-spacing: -0.04em; font-variant-numeric: tabular-nums; }
  .units span { margin-top: 6px; font-size: clamp(12px, 8cqh, 18px); color: var(--accent); font-weight: 550; }
  .dots .big { font-size: min((100cqw - 2 * var(--pad) - 56px) / var(--em, 2), 32cqh); }
  /* Filled column by column, so there are only whole rows and a long wait fades out on the right. */
  .days { flex: 1; min-height: 0; display: grid; grid-template-rows: repeat(auto-fill, 7px); grid-auto-flow: column; grid-auto-columns: 7px; gap: 5px; align-content: center; overflow: hidden; mask: linear-gradient(to right, #000 calc(100% - 16px), transparent); }
  .days i { border-radius: 4px; background: var(--accent); }
  @container (max-height: 130px) { .days { display: none; } }
  @container (max-height: 90px) { .caption { display: none; } }
</style>
