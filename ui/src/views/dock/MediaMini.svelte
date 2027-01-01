<script lang="ts">
  import Music from '@lucide/svelte/icons/music';
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import type { MediaState } from '$lib/types';

  let { media, vertical }: { media: MediaState; vertical: boolean } = $props();
  const t = translator({
    play: ['Abspielen', 'Play'],
    pause: ['Anhalten', 'Pause'],
    next: ['Nächster Titel', 'Next track'],
    player: ['Musik', 'Music'],
  });
  const control = (action: 'playPause' | 'next') => void attempt(() => call('media_control', { action }));
  const label = $derived(`${t(media.playing ? 'pause' : 'play')}: ${media.title}`);
</script>

<div class={['media', { vertical }]} role="group" aria-label={t('player')}>
  <button type="button" class="art" aria-label={label} title={label} onclick={() => control('playPause')}>
    {#if media.art}<img src={media.art} alt="" />{:else}<span class="blank"><Music /></span>{/if}
    <span class={['state', { paused: !media.playing }]}>{#if media.playing}<Pause />{:else}<Play />{/if}</span>
  </button>
  {#if !vertical}
    <span class="text">
      <b>{media.title}</b>
      {#if media.artist}<small>{media.artist}</small>{/if}
    </span>
    <button type="button" class="next" aria-label={t('next')} title={t('next')} onclick={() => control('next')}><SkipForward /></button>
  {/if}
</div>

<style>
  .media { display: flex; align-items: center; gap: 10px; height: var(--across); padding: 0 6px; }
  .vertical { justify-content: center; width: var(--along); height: var(--slot); padding: 0; }
  button { border: 0; padding: 0; background: transparent; color: inherit; display: grid; place-items: center; }
  .art { position: relative; flex: none; width: calc(var(--icon) - 4px); height: calc(var(--icon) - 4px); border-radius: min(var(--radius), calc(var(--icon) * 0.22)); overflow: hidden; }
  img { width: 100%; height: 100%; object-fit: cover; }
  .blank { display: grid; place-items: center; width: 100%; height: 100%; background: color-mix(in oklab, var(--accent2) 60%, var(--accent)); color: var(--bg); }
  .blank :global(svg) { width: 46%; height: 46%; }
  .state { position: absolute; inset: 0; display: grid; place-items: center; background: rgb(var(--bg-rgb) / 0.62); color: var(--text); opacity: 0; transition: opacity 0.15s; }
  .state :global(svg) { width: 44%; height: 44%; fill: currentColor; stroke-width: 1.5; }
  .art:hover .state, .art:focus-visible .state, .paused { opacity: 1; }
  .text { display: grid; gap: 1px; width: 112px; }
  b, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { font-size: 13.5px; font-weight: 650; line-height: 1.25; }
  small { font-size: 12px; line-height: 1.25; opacity: 0.78; }
  .next { width: 30px; height: 30px; border-radius: 9px; }
  .next :global(svg) { width: 17px; height: 17px; }
  .next:hover { background: var(--press); }
</style>
