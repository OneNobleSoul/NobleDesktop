<script lang="ts">
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import SquareIcon from '@lucide/svelte/icons/square';
  import Button from '$lib/components/Button.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, flushSettings } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { FocusMode } from '$lib/types';
  import { useSeconds } from '$lib/widgets/data/now.svelte';
  import { useFocus } from '$lib/widgets/data/sources';
  import { countdownText } from '$lib/widgets/data/time';
  import { currentBlock, remaining, sessionPlan } from './plan';
  import Tasks from './Tasks.svelte';
  import Times from './Times.svelte';

  const t = translator({
    mode: ['Modus', 'Mode'],
    pomodoro: ['Pomodoro', 'Pomodoro'], sprint: ['Sprint', 'Sprint'], deep: ['Tief', 'Deep'],
    pomodoroText: ['Arbeiten und Pausen im Wechsel, nach ein paar Runden eine längere Pause.', 'Work and breaks take turns, with a longer break after a few rounds.'],
    sprintText: ['Kurze Etappen mit nahem Ziel. Gut, wenn das Anfangen schwerfällt, auch mit ADHS.', 'Short stretches with the goal in sight. Good when starting is hard, also with ADHD.'],
    deepText: ['Ein langer Block ohne Unterbrechung, danach eine richtige Pause.', 'One long block without interruption, then a proper break.'],
    label: ['Woran arbeitest du?', 'What are you working on?'],
    start: ['Starten', 'Start'], pause: ['Pause', 'Pause'], resume: ['Weiter', 'Resume'], skip: ['Überspringen', 'Skip'], stop: ['Beenden', 'Stop'],
    work: ['Konzentriert', 'Focused'], break: ['Pause', 'Break'], longBreak: ['Lange Pause', 'Long break'], idle: ['Bereit', 'Ready'], paused: ['Angehalten', 'Paused'],
    round: ['Runde {n} von {all}', 'Round {n} of {all}'],
    done: ['Heute schon {n} Runden geschafft', '{n} rounds done today'], done1: ['Heute schon eine Runde geschafft', 'One round done today'],
    plan: ['Ablauf in Minuten', 'Schedule in minutes'],
  });

  const focus = useFocus();
  const now = useSeconds();
  const session = $derived(focus.value);
  const idle = $derived(session.phase === 'idle');
  let picked = $state<FocusMode>('pomodoro');
  let label = $state('');
  let busy = $state(false);

  const mode = $derived(idle ? picked : session.mode);
  const plan = $derived(sessionPlan(mode, app.settings.focus));
  const block = $derived(currentBlock(plan, session));
  const left = $derived(idle ? plan[0]!.minutes * 60_000 : remaining(session, now.ms));
  const done = $derived(session.totalMs > 0 ? 1 - left / session.totalMs : 0);
  const modes: FocusMode[] = ['pomodoro', 'sprint', 'deep'];

  type Control = 'focus_toggle' | 'focus_skip' | 'focus_stop';
  async function run(work: () => Promise<unknown>): Promise<void> {
    busy = true;
    await attempt(work);
    busy = false;
  }
  const control = (cmd: Control) => run(() => call(cmd));
  const start = () => run(async () => {
    await flushSettings();
    await call('focus_start', { mode: picked, label: label.trim() });
  });
</script>

<div class="split">
  <section class="timer" aria-label={t(session.phase)}>
    {#if idle}
      <Segmented label={t('mode')} value={picked} options={modes.map((m) => ({ value: m, label: t(m) }))} onchange={(m) => (picked = m)} />
    {:else}
      <p class="phase"><b class={{ rest: session.phase !== 'work' }}></b>{t(session.running ? session.phase : 'paused')}{#if session.mode !== 'deep' && session.phase !== 'longBreak'}<span>{t('round', { n: session.round, all: session.rounds })}</span>{/if}</p>
    {/if}
    <time class={{ paused: !idle && !session.running }}>{countdownText(left)}</time>
    <div class="plan" role="img" aria-label={t('plan')}>
      {#each plan as b, i (i)}
        <span class={[b.kind, { past: i < block, now: i === block }]} style:flex-grow={b.minutes} style:--done="{i === block ? done * 100 : 0}%"><i></i>{b.minutes}</span>
      {/each}
    </div>
    {#if idle}
      <p class="about">{t(`${picked}Text`)}</p>
      <form onsubmit={(e) => { e.preventDefault(); void start(); }}>
        <TextField bind:value={label} label={t('label')} placeholder={t('label')} maxlength={80} />
        <Button type="submit" variant="primary" disabled={busy}><Play />{t('start')}</Button>
      </form>
    {:else}
      {#if session.label}<p class="task">{session.label}</p>{/if}
      <div class="controls">
        <Button variant="primary" disabled={busy} onclick={() => void control('focus_toggle')}>{#if session.running}<Pause />{t('pause')}{:else}<Play />{t('resume')}{/if}</Button>
        <Button disabled={busy} onclick={() => void control('focus_skip')}><SkipForward />{t('skip')}</Button>
        <Button variant="ghost" disabled={busy} onclick={() => void control('focus_stop')}><SquareIcon />{t('stop')}</Button>
      </div>
    {/if}
    {#if session.completedToday}<p class="today">{t(session.completedToday === 1 ? 'done1' : 'done', { n: session.completedToday })}</p>{/if}
    {#if idle}<Times {mode} />{/if}
  </section>
  <Tasks onfocus={idle ? (title) => (label = title) : undefined} />
</div>

<style>
  .split { display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(260px, 1fr); gap: 56px; align-items: start; }
  .timer { display: grid; grid-template-columns: minmax(0, 1fr); justify-items: start; gap: 16px; }
  time { font: 760 clamp(84px, 15cqi, 168px) / 0.95 var(--font-display); letter-spacing: -0.04em; font-variant-numeric: tabular-nums; margin-left: -0.03em; }
  .paused { opacity: 0.55; }
  .phase { display: flex; align-items: center; gap: 10px; height: 34px; font-size: 17px; font-weight: 650; }
  .phase span { color: var(--muted); font-weight: 500; }
  .phase b { width: 11px; height: 11px; border-radius: 6px; background: var(--accent); }
  .phase .rest { background: var(--accent2); }
  .plan { display: flex; gap: 4px; width: 100%; }
  .plan span { flex-basis: 0; min-width: 0; display: grid; gap: 5px; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .plan i { height: 10px; border-radius: 5px; background: linear-gradient(90deg, var(--c) var(--done), color-mix(in srgb, var(--c) 32%, transparent) 0); }
  .work { --c: var(--accent); }
  .break, .longBreak { --c: var(--accent2); }
  .plan .past i { background: var(--c); }
  .plan .now { color: var(--text); font-weight: 700; }
  .about, .today { max-width: 52ch; color: var(--muted); font-size: 15px; text-wrap: pretty; }
  .task { font-size: 18px; font-weight: 600; }
  form { display: flex; gap: 8px; width: 100%; }
  form :global(.field) { flex: 1; }
  form :global(input), form :global(.btn), .controls :global(.btn) { height: 44px; font-size: 15px; }
  form :global(.btn), .controls :global(.btn) { padding: 0 20px; }
  .controls { display: flex; flex-wrap: wrap; gap: 8px; }
  @container sheet (max-width: 800px) { .split { gap: 32px; grid-template-columns: minmax(0, 1fr) 240px; } }
</style>
