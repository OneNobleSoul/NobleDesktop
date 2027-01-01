<script lang="ts">
  import ChartColumn from '@lucide/svelte/icons/chart-column';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { axisLines, duration, lastDays, ranking, shares, thisWeek, total, type ChartDay } from '$lib/games/playtime';
  import { call } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import type { PlayedDay } from '$lib/types';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';
  import { gameTones } from './tones';

  interface Props { days: PlayedDay[] }
  let { days }: Props = $props();
  const t = translator({
    title: ['Spielzeit', 'Playtime'],
    today: ['Heute', 'Today'], week: ['Diese Woche', 'This week'], month: ['Letzte 30 Tage', 'Last 30 days'],
    range: ['Letzte 14 Tage', 'Last 14 days'], others: ['Andere', 'Others'], none: ['nicht gespielt', 'not played'],
    empty: ['Noch keine Spielzeit', 'No playtime yet'], emptyText: ['Starte ein Spiel, dann siehst du hier, wie lange du an welchem Tag gespielt hast.', 'Start a game and you will see here how long you played on which day.'],
    forget: ['Spielzeit löschen', 'Delete the playtime'], question: ['Spielzeit löschen?', 'Delete the playtime?'],
    questionText: ['Die gezählte Zeit aller Spiele wird gelöscht, auch die von heute. Das lässt sich nicht zurücknehmen.', 'The counted time of all games is deleted, including today. This cannot be undone.'], confirm: ['Löschen', 'Delete'],
  });
  const DAYS = 14;
  /** More games than this share one colour. */
  const SHOWN = 3;

  const clock = useMinutes();
  const today = $derived(new Date(clock.ms));
  const chart = $derived(lastDays(days, today, DAYS));
  const games = $derived(ranking(chart));
  const shown = $derived(games.slice(0, SHOWN));
  const ids = $derived(shown.map((game) => game.id));
  const lines = $derived(axisLines(Math.max(...chart.map((day) => day.seconds))));
  const top = $derived(lines.at(-1)!);
  const tones = $derived(gameTones(app.settings.appearance.palette));
  const tone = (i: number) => tones[i < ids.length ? i : SHOWN];
  const figures = $derived([['today', chart.at(-1)!.seconds], ['week', total(thisWeek(days, today))], ['month', total(lastDays(days, today, 30))]] as const);

  let asking = $state(false);
  let picked = $state('');
  let pointed = $state('');
  const detail = $derived(chart.find((day) => day.iso === (pointed || picked)));
  const sum = $derived(detail?.seconds ?? total(chart));
  const legend = $derived.by(() => {
    const parts = shares(detail?.games ?? games, ids);
    const names = [...shown.map((game) => game.name), ...(games.length > SHOWN ? [t('others')] : [])];
    return names.map((name, i) => ({ name, seconds: parts[i]! }));
  });

  /** The one day the Tab key reaches. The arrow keys lead to the others. */
  const reached = $derived(chart.some((day) => day.iso === picked) ? picked : chart.at(-1)!.iso);

  /** `90 min` is short enough to stay beside the bars, `1 h 30 min` is not. */
  const mark = (seconds: number) => (seconds % 3600 ? `${seconds / 60}\u00a0min` : duration(seconds));
  const long = (day: ChartDay) => formatDate(day.date, { weekday: 'long', day: 'numeric', month: 'long' });
  const label = (day: ChartDay) => `${long(day)}: ${day.seconds ? `${duration(day.seconds)}, ${day.games.map((game) => `${game.name} ${duration(game.seconds)}`).join(', ')}` : t('none')}`;

  function key(e: KeyboardEvent): void {
    const step = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    const buttons = [...(e.currentTarget as HTMLElement).children] as HTMLElement[];
    const next = step && buttons[buttons.indexOf(e.target as HTMLElement) + step];
    if (!next) return;
    e.preventDefault();
    next.focus();
  }
</script>

<Section title={t('title')} id="playtime">
  {#snippet aside()}
    {#if days.length}<Button size="sm" variant="ghost" onclick={() => (asking = true)}><Trash />{t('forget')}</Button>{/if}
  {/snippet}
  {#if days.length}
    <dl>
      {#each figures as [id, seconds] (id)}<div><dt>{t(id)}</dt><dd>{duration(seconds)}</dd></div>{/each}
    </dl>
    <div class="split">
      <div class="chart">
        <div class="lines" aria-hidden="true">
          {#each lines as line (line)}<span style:top="{100 - (line / top) * 100}%">{mark(line)}</span>{/each}
        </div>
        <div class="days" role="toolbar" aria-label={t('range')} tabindex="-1" onkeydown={key}>
          {#each chart as day, i (day.iso)}
            <button
              type="button" class={{ today: i === DAYS - 1 }} title={label(day)} aria-label={label(day)} aria-pressed={day.iso === picked} tabindex={day.iso === reached ? 0 : -1}
              onclick={() => (picked = day.iso === picked ? '' : day.iso)} onpointerenter={() => (pointed = day.iso)} onpointerleave={() => (pointed = '')} onfocus={() => (pointed = day.iso)} onblur={() => (pointed = '')}
            >
              <span class="plot">
                <span class="bar" style:height="{(day.seconds / top) * 100}%">
                  {#each shares(day.games, ids) as seconds, game (game)}{#if seconds}<i style:flex-grow={seconds} style:background={tone(game)}></i>{/if}{/each}
                </span>
              </span>
              <span>{formatDate(day.date, { weekday: 'short' })}</span>
              <span>{day.date.getDate()}</span>
            </button>
          {/each}
        </div>
      </div>
      <div class="legend">
        <p><strong>{detail ? long(detail) : t('range')}</strong><span>{sum ? duration(sum) : t('none')}</span></p>
        <ul>
          {#each legend as { name, seconds }, i (i)}<li class={{ nothing: !seconds }}><i style:background={tone(i)}></i><span title={name}>{name}</span><b>{duration(seconds)}</b></li>{/each}
        </ul>
      </div>
    </div>
  {:else}
    <Empty icon={ChartColumn} title={t('empty')} text={t('emptyText')} />
  {/if}
</Section>

{#if asking}<Confirm title={t('question')} text={t('questionText')} confirm={t('confirm')} danger onconfirm={() => void attempt(() => call('games_forget'))} onclose={() => (asking = false)} />{/if}

<style>
  dl { display: flex; flex-wrap: wrap; gap: 12px clamp(24px, 5cqi, 44px); margin: 4px 0 8px; }
  dt { color: var(--muted); font-size: 13px; }
  dd { margin: 0; font: 700 clamp(20px, 3.6cqi, 26px) / 1.25 var(--font-display); }
  .split { display: grid; grid-template-columns: minmax(0, 1fr) 250px; gap: 36px; align-items: start; }
  .chart { position: relative; --labels: 40px; }
  .lines { position: absolute; inset: 10px 0 var(--labels); border-bottom: 1px solid rgb(var(--text-rgb) / 0.3); }
  .lines span { position: absolute; left: 0; right: 0; border-top: 1px solid var(--line); color: var(--muted); font-size: 11.5px; line-height: 18px; }
  .days { position: relative; display: grid; grid-template-columns: repeat(14, minmax(0, 1fr)); height: 230px; margin-left: 44px; }
  .days button { display: grid; grid-template-rows: minmax(0, 1fr) 18px 16px; padding: 10px 0 6px; border: 0; border-radius: 8px; background: none; color: var(--muted); font-size: 12px; line-height: 18px; text-align: center; font-variant-numeric: tabular-nums; }
  .days button:hover { background: var(--hover); color: var(--text); }
  .days [aria-pressed='true'] { background: var(--press); color: var(--text); }
  .today { font-weight: 750; }
  .days .today { color: var(--text); }
  .plot { display: flex; align-items: flex-end; justify-content: center; min-height: 0; }
  .bar { display: flex; flex-direction: column-reverse; gap: 2px; width: min(24px, 66%); border-radius: 4px 4px 0 0; overflow: hidden; transition: height 0.3s var(--ease); }
  .bar i { flex: 0 1 0; min-height: 2px; }
  .legend p { display: grid; gap: 1px; padding-bottom: 10px; border-bottom: 1px solid var(--line); }
  .legend strong { font-weight: 650; }
  .legend p span { color: var(--muted); font-variant-numeric: tabular-nums; }
  ul { margin: 0; padding: 6px 0 0; list-style: none; }
  li { display: flex; align-items: center; gap: 10px; min-height: 30px; }
  li i { flex: none; width: 12px; height: 12px; border-radius: 4px; }
  li span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  li b { font-weight: 600; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .nothing { color: var(--muted); }
  .nothing i { opacity: 0.4; }
  @container sheet (max-width: 760px) { .split { grid-template-columns: minmax(0, 1fr); gap: 20px; } }
</style>
