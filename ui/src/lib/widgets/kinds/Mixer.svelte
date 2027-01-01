<script lang="ts">
  import AudioLines from '@lucide/svelte/icons/audio-lines';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { enabled } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { flag } from '../config';
  import { useAudio } from '../data/sources';
  import AppIcon from '../parts/AppIcon.svelte';
  import Hint from '../parts/Hint.svelte';
  import Level from '../parts/Level.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    off: ['Der Mixer ist ausgeschaltet.', 'The mixer is switched off.'],
    none: ['Kein Audiogerät gefunden.', 'No audio device found.'],
    retry: ['Noch einmal', 'Try again'],
    mute: ['{name} stummschalten', 'Mute {name}'],
    unmute: ['{name} wieder einschalten', 'Unmute {name}'],
    silent: ['Gerade spielt keine App etwas ab.', 'No app is playing right now.'],
  });
  const live = useAudio(() => enabled('mixer'));
  const audio = $derived(live.value);
  const sessions = $derived([...audio.sessions].sort((a, b) => Number(b.active) - Number(a.active)));
  const muteLabel = (name: string, muted: boolean): string => t(muted ? 'unmute' : 'mute', { name });
</script>

<ModuleGate module="mixer" icon={AudioLines} off={t('off')}>
  {#if audio.available}
    <div class="mixer">
      <Level large name={audio.device} value={audio.volume} muted={audio.muted} muteLabel={muteLabel(audio.device, audio.muted)}
        onvolume={(volume) => attempt(() => call('audio_set_master', { volume }))} onmute={() => attempt(() => call('audio_set_master', { muted: !audio.muted }))} />
      {#if flag(widget, 'sessions')}
        <div class="sessions">
          {#each sessions as s (s.id)}
            <Level name={s.name} value={s.volume} muted={s.muted} muteLabel={muteLabel(s.name, s.muted)}
              onvolume={(volume) => attempt(() => call('audio_set_session', { id: s.id, volume }))} onmute={() => attempt(() => call('audio_set_session', { id: s.id, muted: !s.muted }))}>
              {#snippet icon()}<AppIcon target={s.exe} name={s.name} />{/snippet}
            </Level>
          {:else}
            <p>{t('silent')}</p>
          {/each}
        </div>
      {/if}
    </div>
  {:else if live.status !== 'loading'}
    <div class="empty"><Hint icon={AudioLines} text={t('none')} action={{ label: t('retry'), run: live.reload }} /></div>
  {/if}
</ModuleGate>

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .mixer { position: absolute; inset: 0; display: flex; flex-direction: column; justify-content: safe center; gap: 10px; padding: calc(var(--pad) * 0.8); }
  .sessions { flex: 1; min-height: 0; display: grid; align-content: start; gap: 6px; overflow-y: auto; border-radius: 12px; }
  p { padding: 6px 4px; color: var(--muted); font-size: 13px; }
  @container (max-height: 124px) { .sessions { display: none; } }
</style>
