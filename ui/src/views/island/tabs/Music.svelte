<script lang="ts">
  import Disc3 from '@lucide/svelte/icons/disc-3';
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import SkipBack from '@lucide/svelte/icons/skip-back';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import Slider from '$lib/components/Slider.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { trackTime } from '$lib/widgets/data/time';
  import Hint from '$lib/widgets/parts/Hint.svelte';
  import Record from '$lib/widgets/parts/Record.svelte';
  import type { Song } from '$lib/media/player.svelte';
  import Lyrics from './Lyrics.svelte';

  let { song }: { song: Song } = $props();
  const t = translator({
    none: ['Gerade läuft nichts. Starte Musik in Spotify, im Browser oder einem anderen Player.', 'Nothing is playing. Start music in Spotify, in the browser or in another player.'],
    failed: ['Die Musiksteuerung antwortet nicht.', 'Music control does not answer.'],
    untitled: ['Ohne Titel', 'Untitled'],
    play: ['Abspielen', 'Play'],
    pause: ['Anhalten', 'Pause'],
    next: ['Nächster Titel', 'Next track'],
    previous: ['Voriger Titel', 'Previous track'],
    position: ['Stelle im Lied', 'Position in the song'],
    at: ['{now} von {all}', '{now} of {all}'],
  });
  const media = $derived(song.media);
  const control = (action: 'playPause' | 'next' | 'previous') => void attempt(() => call('media_control', { action }));

  /** Place of the handle while it is held. */
  let held = $state<number>();
  const shown = $derived(held ?? song.position);
  function seek(ms: number): void {
    held = undefined;
    void attempt(() => song.seek(ms));
  }
</script>

{#if media.available}
  <div class="music">
    <div class="cover">{#if media.art}<img src={media.art} alt={media.album} draggable="false" />{:else}<Record seed={media.title + media.artist} />{/if}</div>
    <div class="names">
      <h2 title={media.title}>{media.title || t('untitled')}</h2>
      <p title={media.artist}>{media.artist}</p>
      <div class="controls">
        <button type="button" aria-label={t('previous')} title={t('previous')} onclick={() => control('previous')}><SkipBack /></button>
        <button type="button" class="main" aria-label={t(media.playing ? 'pause' : 'play')} title={t(media.playing ? 'pause' : 'play')} onclick={() => control('playPause')}>{#if media.playing}<Pause />{:else}<Play />{/if}</button>
        <button type="button" aria-label={t('next')} title={t('next')} onclick={() => control('next')}><SkipForward /></button>
      </div>
    </div>
    {#if media.durationMs > 0}
      <!-- A handle that is back at its old place changes nothing, so there is no change event. -->
      <div class="seek" onlostpointercapture={() => (held = undefined)}>
        <span>{trackTime(shown)}</span>
        <Slider label={t('position')} value={shown} min={0} max={media.durationMs} step={1000} valuetext={t('at', { now: trackTime(shown), all: trackTime(media.durationMs) })} oninput={(ms) => (held = ms)} onchange={seek} />
        <span>{trackTime(media.durationMs)}</span>
      </div>
    {/if}
    <div class="text"><Lyrics {song} /></div>
  </div>
{:else if song.status !== 'loading'}
  <Hint icon={Disc3} text={t(song.status === 'error' ? 'failed' : 'none')} />
{/if}

<style>
  .music { display: grid; grid-template: 'cover names' auto 'seek seek' auto 'text text' minmax(0, 1fr) / auto minmax(0, 1fr); gap: 12px 18px; height: 100%; }
  .cover { grid-area: cover; position: relative; width: 104px; height: 104px; overflow: hidden; border-radius: min(14px, var(--radius)); box-shadow: 0 6px 18px -6px rgb(0 0 0 / 0.5); }
  .cover img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .names { grid-area: names; display: flex; flex-direction: column; min-width: 0; }
  h2 { font: 680 20px/1.2 var(--font-display); letter-spacing: -0.015em; }
  h2, p { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  p { min-height: 1.45em; color: var(--muted); }
  .controls { display: flex; align-items: center; gap: 8px; margin: auto 0 0 -8px; }
  .controls button { display: grid; place-items: center; width: 36px; height: 36px; padding: 0; border: 0; border-radius: 50%; background: none; transition: background 0.15s, transform 0.15s var(--ease); }
  .controls button :global(svg) { width: 18px; height: 18px; fill: currentColor; }
  .controls button:hover { background: var(--hover); }
  .controls button:active { transform: scale(0.92); }
  .controls .main { width: 42px; height: 42px; background: var(--text); color: var(--bg); }
  .controls .main:hover { background: var(--accent); color: var(--on-accent); }
  .seek { grid-area: seek; display: flex; align-items: center; gap: 10px; font-size: 12px; font-variant-numeric: tabular-nums; color: var(--muted); }
  .seek span { flex: none; min-width: 30px; }
  .seek span:last-child { text-align: right; }
  .text { grid-area: text; min-height: 0; container-type: size; }
</style>
