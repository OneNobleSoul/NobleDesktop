<script lang="ts">
  import Mic from '@lucide/svelte/icons/mic';
  import MicOff from '@lucide/svelte/icons/mic-off';
  import Sun from '@lucide/svelte/icons/sun';
  import Volume1 from '@lucide/svelte/icons/volume-1';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { WindowsSettingsPage } from '$lib/types';
  import { useAudio } from '$lib/widgets/data/sources';
  import Level from './Level.svelte';
  import type { System } from './system.svelte';

  interface Props { system: System; hide: () => void }
  let { system, hide }: Props = $props();

  const t = translator({
    volume: ['Lautstärke', 'Volume'], mute: ['Ton ausschalten', 'Mute sound'], unmute: ['Ton einschalten', 'Unmute sound'],
    mixer: ['Programme einzeln regeln', 'Adjust each program'], sound: ['Sound in den Windows-Einstellungen', 'Sound in the Windows settings'],
    mic: ['Mikrofon', 'Microphone'], micMute: ['Mikrofon ausschalten', 'Mute microphone'], micUnmute: ['Mikrofon einschalten', 'Unmute microphone'],
    brightness: ['Helligkeit', 'Brightness'], display: ['Anzeige in den Windows-Einstellungen', 'Display in the Windows settings'],
    silent: ['Kein Ausgabegerät gefunden. Schließe Lautsprecher oder Kopfhörer an.', 'No output device found. Connect speakers or headphones.'],
  });

  const live = useAudio();
  const audio = $derived(live.value);
  const windows = (label: string, page: WindowsSettingsPage) => ({
    label,
    run: async () => {
      if (await attempt(() => call('open_windows_settings', { page }).then(() => true))) hide();
    },
  });
  /** Windows reports changes only once a second, which is too late for a button or a slider. */
  const set = (command: 'audio_set_master' | 'mic_set', change: { volume?: number; muted?: boolean }) => void attempt(async () => {
    await call(command, change);
    live.reload();
  });
  const master = (change: { volume?: number; muted?: boolean }) => set('audio_set_master', change);
  const mic = (change: { volume?: number; muted?: boolean }) => set('mic_set', change);
</script>

{#if audio.available}
  <Level
    icon={audio.muted || audio.volume === 0 ? VolumeX : audio.volume < 0.5 ? Volume1 : Volume2} name={audio.device || t('volume')} label={t('volume')} value={audio.volume}
    onvalue={(volume) => master({ volume, ...(audio.muted && volume > 0 ? { muted: false } : {}) })}
    mute={{ label: t(audio.muted ? 'unmute' : 'mute'), on: audio.muted, run: () => master({ muted: !audio.muted }) }}
    more={enabled('mixer') ? { label: t('mixer'), run: () => void attempt(() => call('flyout_toggle', { id: 'mixer' })) } : windows(t('sound'), 'sound')}
  />
{:else if live.status === 'ready'}
  <p>{t('silent')}</p>
{/if}
{#if audio.mic.available}
  <Level
    icon={audio.mic.muted ? MicOff : Mic} name={audio.mic.device || t('mic')} label={t('mic')} value={audio.mic.volume}
    onvalue={(volume) => mic({ volume })}
    mute={{ label: t(audio.mic.muted ? 'micUnmute' : 'micMute'), on: audio.mic.muted, run: () => mic({ muted: !audio.mic.muted }) }}
    more={windows(t('sound'), 'sound')}
  />
{/if}
{#if system.brightness.available}
  <Level
    icon={Sun} name={t('brightness')} label={t('brightness')} value={system.brightness.level} every={150}
    onvalue={(level) => void system.setBrightness(level)}
    more={windows(t('display'), 'display')}
  />
{/if}

<style>
  p { font-size: 13.5px; line-height: 1.4; color: var(--muted); }
</style>
