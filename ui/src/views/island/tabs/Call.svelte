<script lang="ts">
  import AppWindow from '@lucide/svelte/icons/app-window';
  import Mic from '@lucide/svelte/icons/mic';
  import MicOff from '@lucide/svelte/icons/mic-off';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import type { CallState } from '$lib/types';
  import { countdownText } from '$lib/widgets/data/time';

  interface Props { state: CallState; now: number }
  let { state, now }: Props = $props();
  const t = translator({
    since: ['Dein Mikrofon ist seit {time} in Benutzung', 'Your microphone has been in use for {time}'],
    mute: ['Stumm schalten', 'Mute'],
    unmute: ['Mikrofon anschalten', 'Unmute'],
    heard: ['Dein Mikrofon ist an. Stumm gilt für alle Mikrofone und Programme.', 'Your microphone is on. Mute covers all microphones and programs.'],
    muted: ['Jedes Mikrofon, das gerade benutzt wird, ist stumm.', 'Every microphone in use is muted.'],
    front: ['Fenster zeigen', 'Show window'],
    noWindow: ['{name} hat gerade kein offenes Fenster.', '{name} has no open window right now.'],
  });
  const time = $derived(countdownText(Math.floor(Math.max(0, now - state.since) / 1000) * 1000));

  const mute = () => void attempt(() => call('call_mute', { muted: !state.muted }));
  const show = () => void attempt(async () => {
    const exe = state.exe.toLowerCase();
    const window = (await call('windows_list')).find((w) => w.exe.toLowerCase() === exe);
    if (window) await call('window_activate', { hwnd: window.hwnd });
    else toast(t('noWindow', { name: state.name }));
  });
</script>

<div class="call">
  <AppIcon name={state.name} target={state.exe} size={64} />
  <h2>{state.name}</h2>
  <span class="time" title={t('since', { time })}>{time}</span>
  <div class="actions">
    <button type="button" class={['mic', { muted: state.muted }]} aria-pressed={state.muted} onclick={mute}>
      {#if state.muted}<MicOff />{:else}<Mic />{/if}{t(state.muted ? 'unmute' : 'mute')}
    </button>
    <button type="button" onclick={show}><AppWindow />{t('front')}</button>
  </div>
  <p class="state" role="status">{t(state.muted ? 'muted' : 'heard')}</p>
</div>

<style>
  .call { display: grid; justify-items: center; align-content: center; height: 100%; text-align: center; }
  h2 { max-width: 100%; margin-top: 12px; overflow: hidden; font: 680 20px/1.25 var(--font-display); text-overflow: ellipsis; white-space: nowrap; }
  .time { font: 600 15px/1.4 var(--font-display); font-variant-numeric: tabular-nums; color: var(--muted); }
  .actions { display: flex; gap: 10px; margin: 18px 0 12px; }
  button { display: flex; align-items: center; gap: 9px; height: 42px; padding: 0 18px 0 14px; border: 0; border-radius: min(14px, var(--radius)); background: rgb(var(--text-rgb) / 0.12); font-weight: 650; transition: background 0.15s, transform 0.15s var(--ease); }
  button:hover { background: rgb(var(--text-rgb) / 0.18); }
  button:active { transform: scale(0.97); }
  button :global(svg) { width: 18px; height: 18px; }
  .mic { background: var(--accent); color: var(--on-accent); }
  .mic:hover { background: var(--accent); filter: brightness(1.08); }
  .mic.muted { background: var(--text); color: var(--bg); }
  .state { min-height: 1.45em; font-size: 13px; color: var(--muted); }
</style>
