<script lang="ts">
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { locale, translator } from '$lib/state/i18n.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import { live } from '$lib/tools/live';
  import type { AudioSession, AudioState } from '$lib/types';
  import type { PanelProps } from '../panel';
  import SwitchedOff from '../SwitchedOff.svelte';
  import { sortSessions } from './volume';
  import VolumeRow from './VolumeRow.svelte';

  let { hide }: PanelProps = $props();

  const t = translator({
    quiet: ['Gerade still', 'Silent right now'],
    system: ['Systemsounds', 'System sounds'],
    none: ['Sobald ein Programm Ton abspielt, regelst du es hier einzeln.', 'As soon as a program plays sound, you can adjust it here.'],
    noDevice: ['Kein Ausgabegerät gefunden', 'No output device found'],
    connect: ['Schließe Lautsprecher oder Kopfhörer an. Der Regler erscheint dann von selbst.', 'Connect speakers or headphones. The controls then appear by themselves.'],
  });

  let audio = $state.raw<AudioState>();
  $effect(() => live('audio', () => call('audio_state'), (next) => void setAudio(next)));
  function setAudio(next: AudioState): void {
    audio = next;
  }
  const groups = $derived(sortSessions(audio?.sessions ?? [], locale.current));
  const nameOf = (s: AudioSession) => (s.process ? s.name : t('system'));
</script>

{#snippet rows(list: AudioSession[])}
  {#each list as s (s.id)}
    <VolumeRow
      name={nameOf(s)}
      volume={s.volume}
      muted={s.muted}
      onvolume={(volume) => void attempt(() => call('audio_set_session', { id: s.id, volume }))}
      onmute={(muted) => void attempt(() => call('audio_set_session', { id: s.id, muted }))}
    >
      {#snippet icon()}<AppIcon name={s.process ? s.name : 'systemsounds'} target={s.exe} size={34} />{/snippet}
    </VolumeRow>
  {/each}
{/snippet}

{#if !enabled('mixer')}
  <SwitchedOff module="mixer" {hide} />
{:else if audio && !audio.available}
  <div class="message">
    <h2>{t('noDevice')}</h2>
    <p>{t('connect')}</p>
  </div>
{:else if audio}
  <section class="master" {@attach (section) => section.querySelector('input')?.focus()}>
    <VolumeRow
      large
      name={audio.device}
      volume={audio.volume}
      muted={audio.muted}
      onvolume={(volume) => void attempt(() => call('audio_set_master', { volume }))}
      onmute={(muted) => void attempt(() => call('audio_set_master', { muted }))}
    />
  </section>
  <section class="apps">
    {@render rows(groups.playing)}
    {#if groups.quiet.length}<h2 class="quiet">{t('quiet')}</h2>{@render rows(groups.quiet)}{/if}
    {#if !audio.sessions.length}<p class="none">{t('none')}</p>{/if}
  </section>
{:else}
  <div class="message" aria-busy="true"></div>
{/if}

<style>
  .master { padding: 16px 16px 14px 22px; border-bottom: 1px solid var(--line); }
  .apps { flex: 1; min-height: 0; overflow-y: auto; padding: 8px 16px 12px 22px; }
  .quiet { margin: 10px 0 2px; font-size: 13px; font-weight: 600; color: var(--muted); }
  .none { padding: 14px 0; max-width: 40ch; color: var(--muted); }
  .message { display: grid; align-content: center; justify-items: start; gap: 8px; min-height: 180px; padding: 24px 28px; }
  .message h2 { font: 650 19px/1.25 var(--font-display); }
  .message p { max-width: 38ch; color: var(--muted); }
</style>
