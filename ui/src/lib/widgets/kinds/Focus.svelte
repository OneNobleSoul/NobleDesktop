<script lang="ts">
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import Square from '@lucide/svelte/icons/square';
  import Timer from '@lucide/svelte/icons/timer';
  import IconButton from '../../components/IconButton.svelte';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { app, enabled } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import type { FocusMode } from '../../types';
  import { text } from '../config';
  import { useSeconds } from '../data/now.svelte';
  import { useFocus } from '../data/sources';
  import { countdownText } from '../data/time';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import Ring from '../parts/Ring.svelte';
  import type { WidgetProps } from '../registry';

  let { widget, onconfig }: WidgetProps = $props();
  const t = translator({
    off: ['Der Fokus-Timer ist ausgeschaltet.', 'The focus timer is switched off.'],
    pomodoro: ['Pomodoro', 'Pomodoro'],
    sprint: ['Sprint', 'Sprint'],
    deep: ['Tiefe Arbeit', 'Deep work'],
    work: ['Fokus', 'Focus'],
    break: ['Pause', 'Break'],
    longBreak: ['Lange Pause', 'Long break'],
    paused: ['Angehalten', 'Paused'],
    start: ['Starten', 'Start'],
    pause: ['Anhalten', 'Pause'],
    resume: ['Weiter', 'Resume'],
    skip: ['Abschnitt überspringen', 'Skip this phase'],
    stop: ['Beenden', 'Stop'],
    mode: ['{name}, {n} Minuten', '{name}, {n} minutes'],
    modes: ['Modus', 'Mode'],
    today: ['Heute {n} geschafft', '{n} done today'],
    round: ['Runde {n} von {all}', 'Round {n} of {all}'],
    left: ['noch {time}', '{time} left'],
    failed: ['Der Timer antwortet nicht.', 'The timer does not answer.'],
    retry: ['Noch einmal', 'Try again'],
  });

  const live = useFocus(() => enabled('focus'));
  const focus = $derived(live.value);
  const second = useSeconds(() => focus.running);
  const idle = $derived(focus.phase === 'idle');
  const mode = $derived(text(widget, 'mode') as FocusMode);
  const planned = $derived.by((): Record<FocusMode, number> => {
    const f = app.settings.focus;
    return { pomodoro: f.workMin, sprint: f.sprintMin, deep: f.deepMin };
  });
  const modes: FocusMode[] = ['pomodoro', 'sprint', 'deep'];

  const remaining = $derived(idle ? planned[mode] * 60_000 : focus.running ? Math.max(0, focus.endsAt - second.ms) : focus.remainingMs);
  const part = $derived(idle || !focus.totalMs ? 1 : remaining / focus.totalMs);
  const caption = $derived(idle ? t(mode) : focus.running || !focus.remainingMs ? t(focus.phase as 'work' | 'break' | 'longBreak') : t('paused'));
  const rounds = $derived(Array.from({ length: Math.min(12, focus.rounds) }, (_, i) => i + 1));

  const main = () => void attempt(() => (idle ? call('focus_start', { mode, label: '' }) : call('focus_toggle')));
</script>

<ModuleGate module="focus" icon={Timer} off={t('off')}>
  {#if live.status === 'error'}
    <div class="empty"><Hint icon={Timer} text={t('failed')} action={{ label: t('retry'), run: live.reload }} /></div>
  {:else}
  <div class={['focus', { rest: focus.phase === 'break' || focus.phase === 'longBreak' }]}>
    <div class="dial">
      <Ring value={part} width={7} color="var(--tone)" label={t('left', { time: countdownText(remaining) })}>
        <span class={['time', { long: remaining >= 3600_000 }]}>{countdownText(remaining)}</span>
        <span class="caption">{caption}</span>
      </Ring>
    </div>
    <div class="side">
      {#if idle}
        <div class="modes" role="group" aria-label={t('modes')}>
          {#each modes as m (m)}
            <button type="button" aria-pressed={m === mode} aria-label={t('mode', { name: t(m), n: planned[m] })} title={t(m)} onclick={() => onconfig({ mode: m })}>{planned[m]}</button>
          {/each}
        </div>
      {:else}
        <div class="rounds" title={t('round', { n: focus.round, all: focus.rounds })}>
          {#each rounds as n (n)}<i class={{ past: n < focus.round, now: n === focus.round }}></i>{/each}
        </div>
      {/if}
      <div class="controls">
        {#if !idle}<IconButton label={t('stop')} size={36} onclick={() => attempt(() => call('focus_stop'))}><Square /></IconButton>{/if}
        <button type="button" class="main" aria-label={t(idle ? 'start' : focus.running ? 'pause' : 'resume')} title={t(idle ? 'start' : focus.running ? 'pause' : 'resume')} onclick={main}>
          {#if focus.running && !idle}<Pause />{:else}<Play />{/if}
        </button>
        {#if !idle}<IconButton label={t('skip')} size={36} onclick={() => attempt(() => call('focus_skip'))}><SkipForward /></IconButton>{/if}
      </div>
    </div>
  </div>
  {/if}
</ModuleGate>

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .focus { --tone: var(--accent); position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; gap: 12px; padding: var(--pad); }
  .rest { --tone: var(--accent2); }
  .dial { flex: 1; min-height: 0; aspect-ratio: 1; max-width: 100%; }
  .dial > :global(.ring) { width: 100%; }
  .time { font: 640 25cqw/1 var(--font-display); letter-spacing: -0.045em; font-variant-numeric: tabular-nums; }
  .long { font-size: 19cqw; }
  .caption { margin-top: 2px; font-size: max(11px, 8cqw); font-weight: 550; color: var(--muted); }
  .side { flex: none; display: grid; justify-items: center; gap: 12px; }
  .modes { display: flex; gap: 2px; }
  .modes button { min-width: 40px; height: 30px; padding: 0 8px; border: 0; border-radius: 10px; background: none; color: var(--muted); font-weight: 650; font-variant-numeric: tabular-nums; }
  .modes button:hover { color: var(--text); background: var(--hover); }
  .modes [aria-pressed='true'] { color: var(--text); background: var(--quiet); }
  .rounds { display: flex; gap: 7px; height: 30px; align-items: center; }
  .rounds i { width: 8px; height: 8px; border-radius: 4px; background: rgb(var(--text-rgb) / 0.18); }
  .rounds .past { background: var(--tone); }
  .rounds .now { width: 20px; background: var(--tone); }
  .controls { display: flex; align-items: center; gap: 10px; }
  .controls > :global(.icon svg) { width: 17px; height: 17px; }
  .main { display: grid; place-items: center; width: 48px; height: 48px; padding: 0; border: 0; border-radius: 50%; background: var(--tone); color: var(--on-accent); transition: transform 0.15s var(--ease); }
  .rest .main { color: oklch(from var(--accent2) clamp(0.16, (0.67 - l) * 1000, 0.99) 0 0); }
  .main :global(svg) { width: 20px; height: 20px; fill: currentColor; }
  .main:hover { filter: brightness(1.08); }
  .main:active { transform: scale(0.94); }

  @container (min-aspect-ratio: 3/2) {
    .focus { flex-direction: row; gap: 18px; }
    .dial { flex: none; height: 100%; }
    .side { flex: 1; justify-items: start; min-width: 0; }
    .modes { margin-left: -4px; }
  }
  @container (max-height: 230px) and (max-aspect-ratio: 3/2) {
    .modes, .rounds { display: none; }
    .side { gap: 0; }
  }
  @container (max-height: 150px) and (min-aspect-ratio: 3/2) {
    .modes, .rounds { display: none; }
    .main { width: 38px; height: 38px; }
  }
  @container (max-height: 150px) and (max-aspect-ratio: 3/2) { .side { position: absolute; inset: 0; place-content: center; opacity: 0; } .focus:hover .side, .side:focus-within { opacity: 1; } .focus:hover .dial { opacity: 0.12; } }
</style>
