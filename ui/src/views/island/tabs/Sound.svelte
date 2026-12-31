<script lang="ts">
  import Mic from '@lucide/svelte/icons/mic';
  import MicOff from '@lucide/svelte/icons/mic-off';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { locale, translator } from '$lib/state/i18n.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import type { Live } from '$lib/widgets/data/live.svelte';
  import type { AudioState } from '$lib/types';
  import Hint from '$lib/widgets/parts/Hint.svelte';
  import { sortSessions } from '../../flyout/mixer/volume';
  import VolumeRow from '../../flyout/mixer/VolumeRow.svelte';

  let { audio }: { audio: Live<AudioState> } = $props();
  const t = translator({
    mic: ['Mikrofon', 'Microphone'],
    system: ['Systemsounds', 'System sounds'],
    none: ['Sobald ein Programm Ton abspielt, regelst du es hier einzeln.', 'As soon as a program plays sound, you can adjust it here.'],
    noDevice: ['Schließe Lautsprecher oder Kopfhörer an, dann regelst du sie hier.', 'Connect speakers or headphones to adjust them here.'],
    failed: ['Die Lautstärke lässt sich gerade nicht lesen.', 'The volume cannot be read right now.'],
    retry: ['Noch einmal', 'Try again'],
  });
  const state = $derived(audio.value);
  const programs = $derived.by(() => {
    const { playing, quiet } = sortSessions(state.sessions, locale.current);
    return [...playing, ...quiet];
  });
  const change = (work: () => Promise<unknown>) => void attempt(async () => {
    await work();
    audio.reload();
  });
</script>

{#if audio.status === 'error'}
  <Hint icon={Volume2} text={t('failed')} action={{ label: t('retry'), run: audio.reload }} />
{:else if audio.status === 'ready' && !state.available && !state.mic.available}
  <Hint icon={Volume2} text={t('noDevice')} />
{:else if audio.status === 'ready'}
  <div class="sound">
    {#if state.available}
      <VolumeRow large name={state.device} volume={state.volume} muted={state.muted}
        onvolume={(volume) => change(() => call('audio_set_master', { volume }))} onmute={(muted) => change(() => call('audio_set_master', { muted }))} />
    {/if}
    {#if state.mic.available}
      <VolumeRow name={state.mic.device || t('mic')} volume={state.mic.volume} muted={state.mic.muted}
        onvolume={(volume) => change(() => call('mic_set', { volume }))} onmute={(muted) => change(() => call('mic_set', { muted }))}>
        {#snippet icon()}<span class="mic" title={t('mic')}>{#if state.mic.muted}<MicOff />{:else}<Mic />{/if}</span>{/snippet}
      </VolumeRow>
    {/if}
    {#each programs as s (s.id)}
      <VolumeRow name={s.process ? s.name : t('system')} volume={s.volume} muted={s.muted}
        onvolume={(volume) => change(() => call('audio_set_session', { id: s.id, volume }))} onmute={(muted) => change(() => call('audio_set_session', { id: s.id, muted }))}>
        {#snippet icon()}<AppIcon name={s.process ? s.name : 'systemsounds'} target={s.exe} size={34} />{/snippet}
      </VolumeRow>
    {:else}
      {#if state.available}<p>{t('none')}</p>{/if}
    {/each}
  </div>
{/if}

<style>
  /* Reaches down to the edge of the panel, where the list fades out. */
  .sound { margin: 0 -14px -20px 0; padding: 0 14px 22px 0; overflow-y: auto; mask-image: linear-gradient(#000 calc(100% - 30px), transparent); }
  .mic { display: grid; place-items: center; width: 34px; height: 34px; border-radius: min(10px, var(--radius)); background: var(--text); color: var(--bg); }
  .mic :global(svg) { width: 18px; height: 18px; }
  p { padding: 12px 0; max-width: 40ch; color: var(--muted); }
</style>
