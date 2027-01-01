<script lang="ts">
  import Disc3 from '@lucide/svelte/icons/disc-3';
  import MicVocal from '@lucide/svelte/icons/mic-vocal';
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import SkipBack from '@lucide/svelte/icons/skip-back';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import { useSong } from '$lib/media/player.svelte';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { enabled, patch } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { flag } from '../config';
  import { isPreview } from '../context';
  import { useMedia, usePaused } from '../data/sources';
  import { trackTime } from '../data/time';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import Record from '../parts/Record.svelte';
  import Words from '../parts/Words.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    off: ['Die Musiksteuerung ist ausgeschaltet.', 'Music control is switched off.'],
    none: ['Gerade läuft nichts.', 'Nothing is playing.'],
    failed: ['Die Musiksteuerung antwortet nicht.', 'Music control does not answer.'],
    retry: ['Noch einmal', 'Try again'],
    untitled: ['Ohne Titel', 'Untitled'],
    play: ['Abspielen', 'Play'],
    pause: ['Anhalten', 'Pause'],
    next: ['Nächster Titel', 'Next track'],
    previous: ['Voriger Titel', 'Previous track'],
    words: ['Songtext zeigen. Dafür gehen Titel, Interpret, Album und Länge der Lieder an lrclib.net.', 'Show lyrics. This sends title, artist, album and length of the songs to lrclib.net.'],
    position: ['Stelle im Lied', 'Position in the song'],
    at: ['{now} von {all}', '{now} of {all}'],
  });
  const preview = isPreview();
  const live = useMedia(() => enabled('media'));
  const paused = usePaused();
  const song = useSong(() => !paused.value);
  const media = $derived(song.media);
  /** Place of the handle while it is held. */
  let held = $state<number>();
  const position = $derived(held ?? song.position);
  const seek = (ms: number) => void attempt(() => song.seek(ms));

  /** The next song is looked up while its predecessor's place stays free, so the layout does not jump. */
  let reading = $state(false);
  $effect.pre(() => {
    if (song.lyrics.status !== 'loading') reading = flag(widget, 'lyrics') && song.lyrics.status === 'ready';
  });
  const control = (action: 'playPause' | 'next' | 'previous') => void attempt(() => call('media_control', { action }));
</script>

<ModuleGate module="media" icon={Disc3} off={t('off')}>
  {#if media.available}
    <div class={['media', { reading }]}>
      {#if media.art && flag(widget, 'backdrop')}<img class="backdrop" src={media.art} alt="" />{/if}
      <div class="art">{#if media.art}<img src={media.art} alt={media.album} draggable="false" />{:else}<Record seed={media.title + media.artist} />{/if}</div>
      <div class="info">
        <div class="names">
          <h3 title={media.title}>{media.title || t('untitled')}</h3>
          <p title={media.artist}>{media.artist}</p>
        </div>
        {#if media.durationMs > 0}
          <div class="progress">
            <!-- A handle that is back at its old place changes nothing, so there is no change event. -->
            <input type="range" min="0" max={media.durationMs} step="1000" value={position} style:--at="{(position / media.durationMs) * 100}%" aria-label={t('position')} aria-valuetext={t('at', { now: trackTime(position), all: trackTime(media.durationMs) })}
              oninput={(e) => (held = e.currentTarget.valueAsNumber)} onchange={(e) => { held = undefined; seek(e.currentTarget.valueAsNumber); }} onlostpointercapture={() => (held = undefined)} />
            <span>{trackTime(position)}</span><span>{trackTime(media.durationMs)}</span>
          </div>
        {/if}
        <div class="controls">
          <button type="button" aria-label={t('previous')} title={t('previous')} onclick={() => control('previous')}><SkipBack /></button>
          <button type="button" class="main" aria-label={t(media.playing ? 'pause' : 'play')} title={t(media.playing ? 'pause' : 'play')} onclick={() => control('playPause')}>{#if media.playing}<Pause />{:else}<Play />{/if}</button>
          <button type="button" aria-label={t('next')} title={t('next')} onclick={() => control('next')}><SkipForward /></button>
          {#if song.lyrics.status === 'off' && flag(widget, 'lyrics') && !preview}
            <button type="button" class="offer" aria-label={t('words')} title={t('words')} onclick={() => patch({ modules: { lyrics: true } })}><MicVocal /></button>
          {/if}
        </div>
      </div>
      {#if reading}
        <div class="text">{#if song.lyrics.status === 'ready'}<Words lyrics={song.lyrics} line={song.line} onseek={seek} />{/if}</div>
      {/if}
    </div>
  {:else if live.status === 'error'}
    <div class="empty"><Hint icon={Disc3} text={t('failed')} action={{ label: t('retry'), run: live.reload }} /></div>
  {:else if live.status === 'ready'}
    <div class="empty"><Hint icon={Disc3} text={t('none')} /></div>
  {/if}
</ModuleGate>

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .media { position: absolute; inset: 0; display: flex; }
  .backdrop { position: absolute; inset: -12%; width: 124%; height: 124%; object-fit: cover; filter: blur(34px) saturate(1.3); opacity: 0.45; }
  .art { position: relative; flex: none; height: 100%; aspect-ratio: 1; }
  .art img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .info { position: relative; flex: 1; min-width: 0; display: flex; flex-direction: column; justify-content: space-between; gap: 6px; padding: calc(var(--pad) * 0.85) var(--pad); }
  .names { min-width: 0; line-height: 1.3; }
  h3 { font: 650 clamp(15px, 6cqw, 22px)/1.2 var(--font-display); letter-spacing: -0.015em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  p { color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .progress { display: grid; grid-template-columns: 1fr auto; gap: 4px; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
  /* The bar is thin, the area for the mouse is not. */
  input { grid-column: 1 / -1; appearance: none; width: 100%; height: 16px; margin: -6px 0; border-radius: 8px; background: none; cursor: pointer; --thick: 4px; }
  input:hover, input:focus-visible { --thick: 6px; }
  input::-webkit-slider-runnable-track { display: flex; align-items: center; height: 16px; background: linear-gradient(90deg, var(--text) var(--at), rgb(var(--text-rgb) / 0.18) 0) center / 100% var(--thick) no-repeat; mask: linear-gradient(#000 0 0) center / 100% var(--thick) no-repeat; }
  input::-webkit-slider-thumb { appearance: none; width: 2px; height: 16px; background: none; }
  .controls { position: relative; display: flex; align-items: center; gap: 6px; margin-left: -8px; }
  button { flex: none; display: grid; place-items: center; width: 34px; height: 34px; padding: 0; border: 0; border-radius: 50%; background: none; transition: background 0.15s, transform 0.15s var(--ease); }
  button :global(svg) { width: 18px; height: 18px; fill: currentColor; }
  button:hover { background: var(--hover); }
  button:active { transform: scale(0.92); }
  .main { background: var(--text); color: var(--bg); }
  .main:hover { background: var(--accent); color: var(--on-accent); }
  .offer { display: none; position: absolute; right: -8px; color: var(--muted); }
  .offer:hover { color: var(--text); }
  .offer :global(svg) { fill: none; }

  .text { display: none; position: relative; min-width: 0; min-height: 0; container-type: size; }

  @container (max-height: 139px) { .progress span { display: none; } }
  @container (max-height: 124px) { .progress { display: none; } .info { justify-content: center; } }
  @container (max-height: 100px) and (max-width: 240px) { .controls { display: none; } }
  @container (max-width: 250px) and (min-aspect-ratio: 5/4) {
    .art { width: 40cqw; aspect-ratio: auto; }
    button:first-child { display: none; }
    .controls { margin-left: 0; }
  }
  @container (max-aspect-ratio: 5/4) {
    .media { flex-direction: column; }
    .art { height: auto; flex: 1; min-height: 0; aspect-ratio: auto; width: 100%; }
    .info { flex: none; gap: 10px; }
    .controls { justify-content: center; margin-left: 0; gap: 14px; }
    .main { width: 44px; height: 44px; }
  }

  /* With words: beside the song in a wide widget, below it in a tall one. */
  @container (min-width: 460px) and (min-height: 124px) and (max-height: 239px) {
    .reading .info { flex: 0 1 34cqw; }
    .reading .text { display: block; flex: 1; margin-right: var(--pad); }
    .offer { display: grid; }
  }
  @container (min-width: 220px) and (min-height: 240px) {
    .offer { display: grid; }
    .reading { display: grid; grid-template: 'art names' auto 'text text' minmax(0, 1fr) 'progress progress' auto 'controls controls' auto / auto minmax(0, 1fr); gap: 10px 14px; padding: var(--pad); }
    .reading .info { display: contents; }
    .reading .art { grid-area: art; width: clamp(48px, 17cqmin, 84px); height: auto; aspect-ratio: 1; overflow: hidden; border-radius: min(12px, var(--radius) * 0.6); }
    .reading .names { grid-area: names; position: relative; align-self: center; }
    .reading .text { grid-area: text; display: block; }
    .reading .progress { grid-area: progress; position: relative; }
    .reading .controls { grid-area: controls; position: relative; justify-content: center; margin: 0; gap: 14px; }
  }
  @container (max-height: 329px) {
    .reading .controls { gap: 8px; }
    .reading .main { width: 34px; height: 34px; }
  }
  @container (min-width: 380px) and (min-height: 240px) {
    .reading { grid-template: 'art names controls' auto 'text text text' minmax(0, 1fr) 'progress progress progress' auto / auto minmax(0, 1fr) auto; }
  }
</style>
