<script lang="ts">
  import Gamepad from '@lucide/svelte/icons/gamepad-2';
  import { duration, ranking, thisWeek, total, type ChartDay } from '../../games/playtime';
  import { formatDate, translator } from '../../state/i18n.svelte';
  import { isoDay } from '../data/calendar';
  import { useMinutes } from '../data/now.svelte';
  import { useGames } from '../data/sources';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import type { WidgetProps } from '../registry';

  let {}: WidgetProps = $props();
  const t = translator({
    week: ['diese Woche', 'this week'],
    since: ['seit {time}', 'for {time}'], now: ['gerade gestartet', 'just started'], started: ['{name}, gestartet um {time} Uhr', '{name}, started at {time}'],
    none: ['nicht gespielt', 'not played'],
    empty: ['Diese Woche hast du noch nicht gespielt.', 'You have not played this week yet.'],
    off: ['Die Spielzeit ist ausgeschaltet.', 'Playtime is switched off.'],
    failed: ['Die Spielzeit konnte nicht geladen werden.', 'The playtime could not be loaded.'], retry: ['Noch einmal', 'Try again'],
  });
  const LISTED = 4;

  const live = useGames();
  const clock = useMinutes();
  const today = $derived(isoDay(new Date(clock.ms)));
  const week = $derived(thisWeek(live.value.days, new Date(clock.ms)));
  const played = $derived(total(week));
  const longest = $derived(Math.max(1, ...week.map((day) => day.seconds)));
  const games = $derived(ranking(week).slice(0, LISTED));
  const game = $derived(live.value.running);
  const lasts = $derived(game ? Math.floor((clock.ms - game.since) / 1000) : 0);

  const label = (day: ChartDay) => `${formatDate(day.date, { weekday: 'long' })}: ${day.seconds ? duration(day.seconds) : t('none')}`;
</script>

<ModuleGate module="games" icon={Gamepad} off={t('off')}>
  {#if live.status === 'error'}
    <div class="empty"><Hint icon={Gamepad} text={t('failed')} action={{ label: t('retry'), run: live.reload }} /></div>
  {:else if played || game}
    <div class={['playtime', { running: game }]}>
      <div class="head">
        <p class="sum"><b>{duration(played)}</b> <span>{t('week')}</span></p>
        {#if game}
          <p class="game" title={t('started', { name: game.name, time: formatDate(game.since, { hour: '2-digit', minute: '2-digit' }) })}><b>{game.name}</b> <span>{lasts < 60 ? t('now') : t('since', { time: duration(lasts) })}</span></p>
        {/if}
      </div>
      <div class="week" role="img" aria-label={week.filter((day) => day.iso <= today).map(label).join(', ')}>
        {#each week as day (day.iso)}
          <div class={{ today: day.iso === today, future: day.iso > today }} title={day.iso > today ? undefined : label(day)}>
            <span class="plot"><i style:height="max(3px, {(day.seconds / longest) * 100}%)">{#if day.seconds}<small>{duration(day.seconds)}</small>{/if}</i></span>
            <span class="name">{formatDate(day.date, { weekday: 'short' })}</span>
            <span class="name letter">{formatDate(day.date, { weekday: 'narrow' })}</span>
          </div>
        {/each}
      </div>
      <ul>
        {#each games as { id, name, seconds } (id)}<li><span title={name}>{name}</span><b>{duration(seconds)}</b></li>{/each}
      </ul>
    </div>
  {:else if live.status === 'ready'}
    <div class="empty"><Hint icon={Gamepad} text={t('empty')} /></div>
  {/if}
</ModuleGate>

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .playtime { position: absolute; inset: 0; display: grid; grid-template: 'head' auto 'week' minmax(0, 1fr) / minmax(0, 1fr); gap: clamp(7px, 5cqh, 18px) 28px; padding: var(--pad); }
  .head { grid-area: head; display: grid; gap: 4px; min-width: 0; }
  .sum { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 8px; white-space: nowrap; }
  /* As large as `12 h 45 min` can be in the widest font. */
  .sum b { font: 700 clamp(12px, min((100cqw - 2 * var(--pad)) / 6.4, 7px + 9cqmin), 40px) / 1.15 var(--font-display); letter-spacing: -0.02em; }
  .sum span, .game span { color: var(--muted); }
  .game { display: flex; gap: 6px; min-width: 0; font-size: 13px; white-space: nowrap; }
  .game b { min-width: 0; overflow: hidden; text-overflow: ellipsis; font-weight: 650; }
  .game::before { content: ''; flex: none; align-self: center; width: 8px; height: 8px; border-radius: 4px; background: var(--accent); }

  .week { grid-area: week; container: week / inline-size; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: clamp(3px, 1.5cqw, 10px); min-height: 0; }
  .week > div { display: grid; grid-template-rows: minmax(0, 1fr) auto; gap: 4px; min-width: 0; min-height: 0; text-align: center; }
  .plot { display: flex; align-items: flex-end; justify-content: center; min-height: 0; }
  i { position: relative; width: min(34px, 76%); border-radius: 5px 5px 2px 2px; background: color-mix(in srgb, var(--accent) 55%, transparent); transition: height 0.4s var(--ease); font-style: normal; }
  .today i { background: var(--accent); }
  .name { color: var(--muted); font-size: 12px; line-height: 1.2; white-space: nowrap; }
  .letter { display: none; }
  .today .name { color: var(--text); font-weight: 700; }
  .future i { visibility: hidden; }
  small { display: none; position: absolute; bottom: calc(100% + 3px); left: 50%; translate: -50%; color: var(--muted); font-size: 11.5px; line-height: 1.2; white-space: nowrap; }
  .today small { color: var(--text); font-weight: 650; }

  ul { grid-area: games; display: none; margin: 0; padding: 0; list-style: none; }
  li { display: flex; justify-content: space-between; gap: 12px; min-width: 0; padding: 4px 0; white-space: nowrap; }
  li span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  li b { font-weight: 600; font-variant-numeric: tabular-nums; }

  @container week (min-width: 490px) {
    .plot { padding-top: 18px; }
    small { display: block; }
  }
  @container week (max-width: 215px) {
    .name { display: none; }
    .letter { display: block; }
  }
  @container week (max-width: 80px) { .letter { display: none; } }
  @container (max-width: 299px) { .game { flex-wrap: wrap; gap: 0 6px; } .game b { max-width: calc(100% - 14px); } }
  @container (max-width: 219px) { .sum span, .game { font-size: 12.5px; } }
  @container (max-width: 129px) {
    .week { gap: 2px; }
    .sum span, .game { font-size: 11px; }
    .game span { white-space: normal; }
  }
  /* Flat: the numbers beside the bars. */
  @container (max-height: 124px) and (min-width: 220px) {
    .playtime { grid-template: 'head week' minmax(0, 1fr) / auto minmax(0, 1fr); }
    .head { align-content: center; }
    .sum { display: grid; }
  }
  /* In small ones the letters go first, then the bars. */
  @container (max-height: 84px) or ((max-height: 119px) and (max-width: 219px)) { .name { display: none; } }
  @container (max-height: 89px) { .running .sum { display: flex; } }
  @container (max-height: 89px) and (max-width: 439px) { .running .sum { display: none; } }
  @container (max-height: 89px) and (max-width: 219px) {
    .playtime { align-content: center; grid-template: 'head' auto / minmax(0, 1fr); }
    .week { display: none; }
  }
  @container (max-height: 164px) and (max-width: 299px) { .running .name { display: none; } }
  @container ((max-height: 164px) and (max-width: 199px)) or ((max-height: 129px) and (max-width: 439px)) {
    .running { align-content: center; grid-template: 'head' auto / minmax(0, 1fr); }
    .running .week { display: none; }
  }
  @container (min-width: 480px) and (min-height: 170px) and (max-height: 319px) {
    .playtime { grid-template: 'head head' auto 'week games' minmax(0, 1fr) / minmax(0, 1fr) minmax(0, 190px); }
    ul { display: block; align-self: end; }
  }
  @container (min-height: 320px) {
    .playtime { grid-template: 'head' auto 'week' minmax(0, 1fr) 'games' auto / minmax(0, 1fr); }
    ul { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(180px, 100%), 1fr)); gap: 0 36px; }
  }
  @container (min-height: 320px) and (max-width: 219px) {
    li { display: grid; gap: 0; font-size: 13px; line-height: 1.3; }
    li b { color: var(--muted); font-weight: 500; }
  }
</style>
