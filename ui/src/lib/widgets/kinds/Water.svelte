<script lang="ts">
  import GlassWater from '@lucide/svelte/icons/glass-water';
  import Minus from '@lucide/svelte/icons/minus';
  import Plus from '@lucide/svelte/icons/plus';
  import { attempt } from '../../components/toast.svelte';
  import { formatNumber, translator } from '../../state/i18n.svelte';
  import { flag, text } from '../config';
  import { isoDay } from '../data/calendar';
  import { countOn, glassesADay, toneOf, WATER, WATER_COLOR } from '../data/habits';
  import { changeWater } from '../data/habitStore';
  import { useMinutes } from '../data/now.svelte';
  import { useHabits } from '../data/sources';
  import Hint from '../parts/Hint.svelte';
  import Vessel from '../parts/Vessel.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    habit: ['Wasser trinken', 'Drink water'],
    of: ['von {n}', 'of {n}'],
    left: ['Noch {n} bis zum Ziel', '{n} to go'],
    start: ['Klick ins Glas für das erste', 'Click the glass for the first one'],
    startDrop: ['Klick auf den Tropfen für das erste Glas', 'Click the drop for the first glass'],
    reached: ['Ziel erreicht', 'Goal reached'],
    amount: ['{now} von {all} Litern', '{now} of {all} litres'],
    add: ['Ein Glas mehr, {count} von {goal}', 'One more glass, {count} of {goal}'],
    remove: ['Ein Glas zurücknehmen', 'Take one glass back'],
    failed: ['Dein Wasser von heute konnte nicht geladen werden.', 'Today’s water could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
  });

  const live = useHabits();
  const minute = useMinutes();
  const today = $derived(isoDay(new Date(minute.ms)));
  const habit = $derived(live.value.find((h) => h.id === WATER));
  const count = $derived(habit ? countOn(habit, today) : 0);
  const glass = $derived(Number(text(widget, 'cup')));
  const goal = $derived(Math.max(1, habit?.goal ?? glassesADay(glass)));
  const drop = $derived(text(widget, 'style') === 'drop');
  const litres = (cups: number) => {
    const ml = cups * glass;
    return formatNumber(ml / 1000, ml % 1000 === 0 ? 0 : ml % 100 === 0 ? 1 : 2);
  };
  const status = $derived(count >= goal ? t('reached') : count === 0 ? t(drop ? 'startDrop' : 'start') : t('left', { n: goal - count }));

  const change = (by: number) => void attempt(() => changeWater(today, t('habit'), goal, (n) => n + by));
</script>

{#if live.status === 'error'}
  <div class="empty"><Hint icon={GlassWater} text={t('failed')} action={{ label: t('retry'), run: live.reload }} /></div>
{:else}
  <div class="water" style={toneOf(habit ? habit.color : WATER_COLOR)}>
    <button type="button" class="vessel" aria-label={t('add', { count, goal })} title={t('add', { count, goal })} onclick={() => change(1)}>
      <Vessel shape={drop ? 'drop' : 'glass'} share={count / goal} {goal} />
    </button>
    <div class="info">
      <p class="count" aria-live="polite"><b>{count}</b> <span>{t('of', { n: goal })}</span></p>
      <p class={['status', { reached: count >= goal }]}>{status}</p>
      {#if flag(widget, 'litres')}<p class="litres">{t('amount', { now: litres(count), all: litres(goal) })}</p>{/if}
      <div class="tools">
        <button type="button" aria-label={t('remove')} title={t('remove')} disabled={count === 0} onclick={() => change(-1)}><Minus /></button>
        <button type="button" class="plus" aria-label={t('add', { count, goal })} onclick={() => change(1)}><Plus /></button>
      </div>
    </div>
  </div>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .water { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: min(4cqh, 16px); padding: var(--pad); text-align: center; }
  .vessel { flex: 1; min-height: 0; max-width: 100%; aspect-ratio: 0.82; padding: 0; border: 0; border-radius: 14px; background: none; transition: scale 0.25s cubic-bezier(0.3, 0, 0.1, 1); }
  .vessel:hover { scale: 1.02; }
  .vessel:active { scale: 0.97; }
  .info { flex: none; position: relative; display: grid; justify-items: center; gap: 2px; max-width: 100%; }
  .count { white-space: nowrap; line-height: 1; }
  .count b { font: 700 clamp(24px, 15cqmin, 56px)/1 var(--font-display); letter-spacing: -0.03em; font-variant-numeric: tabular-nums; }
  .count span { color: var(--muted); font-weight: 600; font-size: clamp(13px, 5.5cqmin, 20px); }
  .status { color: var(--muted); line-height: 1.3; text-wrap: balance; }
  .reached { color: color-mix(in srgb, var(--tone) 65%, var(--text)); font-weight: 650; }
  .litres { color: var(--muted); font-size: 12.5px; white-space: nowrap; }
  .tools { display: flex; gap: 8px; margin-top: 8px; }
  .tools button { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border: 0; border-radius: 50%; background: rgb(var(--text-rgb) / 0.1); color: var(--text); transition: background 0.15s; }
  .tools button:hover { background: rgb(var(--text-rgb) / 0.2); }
  .tools button:disabled { opacity: 0.35; pointer-events: none; }
  .tools :global(svg) { width: 16px; height: 16px; stroke-width: 2.4; }
  .plus { display: none; }

  @container (min-aspect-ratio: 13/10) {
    .water { flex-direction: row; gap: max(14px, 5cqw); text-align: left; }
    .vessel { flex: 0 0 auto; height: 100%; max-width: 42%; }
    .info { flex: 0 1 auto; min-width: 0; justify-items: start; }
    .count b { font-size: clamp(24px, 26cqh, 72px); }
    .count span { font-size: clamp(13px, 9cqh, 22px); }
  }
  /* Small: the glass and the number. Pointing at it brings the way back. */
  @container (max-height: 219px) and (max-aspect-ratio: 13/10) {
    .status, .litres { display: none; }
    .tools { position: absolute; right: calc(-32px - 8px); top: 50%; margin: -16px 0 0; opacity: 0; }
    .water:hover .tools, .water:focus-within .tools { opacity: 1; }
  }
  /* The hint for the first glass can take two lines. */
  @container (max-height: 169px) and (min-aspect-ratio: 13/10) { .litres { display: none; } }
  @container (max-height: 139px) and (min-aspect-ratio: 13/10) {
    .status, .litres { display: none; }
    .tools { margin-top: 6px; }
    .tools button { width: 26px; height: 26px; }
  }
  @container (max-width: 139px) {
    .litres { display: none; }
    .tools button { width: 26px; height: 26px; }
  }
  @container (max-width: 139px) and (max-height: 139px) {
    .water { flex-direction: row; gap: 8px; }
    .vessel { flex: 0 1 auto; height: 100%; max-width: 56%; }
    .count b, .count span { display: block; }
    .tools { right: 50%; top: auto; bottom: -34px; margin: 0 -13px 0 0; }
  }
  @container (max-width: 89px) {
    .water { padding-inline: 8px; }
    .count span { display: none; }
    .tools { gap: 4px; }
  }
</style>
