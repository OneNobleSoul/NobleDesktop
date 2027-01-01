<script lang="ts">
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { MediaState } from '$lib/types';

  const t = translator({ play: ['Abspielen', 'Play'], pause: ['Pause', 'Pause'], next: ['Nächster Titel', 'Next track'] });
  let media = $state.raw<MediaState | null>(null);
  $effect(() => live('media', () => call('media_state'), (next) => (media = next)));
</script>

{#if media}
  <div class="player">
    <svg viewBox="0 0 100 100" aria-hidden="true">
      <rect width="100" height="100" fill="#1d2a4d" /><circle cx="68" cy="32" r="13" fill="#f4e3b5" />
      <path d="M0 74q25-16 50-6t50-9v41H0z" fill="#31497c" /><path d="M0 88 100 78" stroke="#f0b35f" stroke-width="3" /><path d="M0 94 100 84" stroke="#f0b35f" stroke-opacity=".4" stroke-width="2" />
    </svg>
    <div>
      <b>{media.title}</b><span>{media.artist}</span>
      <i style:--done={media.durationMs ? media.positionMs / media.durationMs : 0}></i>
      <p>
        <IconButton label={t(media.playing ? 'pause' : 'play')} size={36} onclick={() => attempt(() => call('media_control', { action: 'playPause' }))}>{#if media.playing}<Pause />{:else}<Play />{/if}</IconButton>
        <IconButton label={t('next')} size={36} onclick={() => attempt(() => call('media_control', { action: 'next' }))}><SkipForward /></IconButton>
      </p>
    </div>
  </div>
{/if}

<style>
  .player { --text: var(--w-text); display: grid; grid-template-columns: auto 1fr; align-items: center; gap: 18px; height: 100%; padding: 14px 20px 14px 14px; }
  svg { width: 118px; border-radius: 6px; }
  div > div { display: grid; }
  b { font-size: 18px; }
  span { color: var(--w-muted); }
  i { height: 4px; margin-top: 14px; border-radius: 2px; background: linear-gradient(to right, var(--accent) calc(var(--done) * 100%), var(--w-line) 0); }
  p { display: flex; gap: 2px; margin: 6px 0 0 -8px; }
</style>
