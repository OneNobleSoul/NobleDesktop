<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { FocusMode, Settings } from '$lib/types';
  import Stepper from '../../parts/Stepper.svelte';

  interface Props { mode: FocusMode }
  let { mode }: Props = $props();

  const t = translator({
    title: ['Zeiten anpassen', 'Adjust times'],
    workMin: ['Arbeiten', 'Work'], breakMin: ['Pause', 'Break'], longBreakMin: ['Lange Pause', 'Long break'], rounds: ['Runden bis zur langen Pause', 'Rounds until the long break'],
    sprintMin: ['Sprint', 'Sprint'], sprintBreakMin: ['Pause', 'Break'], deepMin: ['Block', 'Block'],
    sound: ['Ton beim Wechsel', 'Sound on change'],
  });

  type Minutes = Exclude<keyof Settings['focus'], 'sound'>;
  const fields: Record<FocusMode, Minutes[]> = { pomodoro: ['workMin', 'breakMin', 'longBreakMin', 'rounds'], sprint: ['sprintMin', 'sprintBreakMin', 'longBreakMin', 'rounds'], deep: ['deepMin', 'longBreakMin'] };
  const limits: Record<Minutes, [min: number, max: number, step: number]> = {
    workMin: [5, 90, 5], breakMin: [1, 30, 1], longBreakMin: [5, 60, 5], rounds: [1, 8, 1], sprintMin: [3, 25, 1], sprintBreakMin: [1, 15, 1], deepMin: [30, 240, 10],
  };
  const f = $derived(app.settings.focus);
</script>

<details>
  <summary>{t('title')}</summary>
  <div>
    {#each fields[mode] as key (key)}
      <Field label={t(key)}><Stepper label={t(key)} value={f[key]} min={limits[key][0]} max={limits[key][1]} step={limits[key][2]} unit={key === 'rounds' ? '' : 'min'} onchange={(value) => patch({ focus: { [key]: value } })} /></Field>
    {/each}
    <Field label={t('sound')}><Toggle checked={f.sound} label={t('sound')} onchange={(sound) => patch({ focus: { sound } })} /></Field>
  </div>
</details>

<style>
  details { width: 100%; margin-top: 8px; }
  summary { width: max-content; padding: 4px 0; color: var(--muted); font-weight: 600; border-radius: 4px; }
  summary:hover, details[open] summary { color: var(--text); }
  div { margin-top: 6px; }
</style>
