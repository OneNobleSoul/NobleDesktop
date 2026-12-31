<script lang="ts">
  import Disc3 from '@lucide/svelte/icons/disc-3';
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import SkipBack from '@lucide/svelte/icons/skip-back';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { enabled } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { flag } from '../config';
  import { useSeconds } from '../data/now.svelte';
  import { useMedia } from '../data/sources';
  import { trackTime } from '../data/time';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import Record from '../parts/Record.svelte';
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
    progress: ['Fortschritt', 'Progress'],
  });
  const live = useMedia(() => enabled('media'));
  const media = $derived(live.value);
  const second = useSeconds(() => media.playing);
  const position = $derived(Math.min(media.durationMs, media.positionMs + (media.playing ? Math.max(0, second.ms - media.at) : 0)));
  const control = (action: 'playPause' | 'next' | 'previous') => void attempt(() => call('media_control', { action }));
</script>

<ModuleGate module="media" icon={Disc3} off={t('off')}>
  {#if media.available}
    <div class="media">
      {#if media.art && flag(widget, 'backdrop')}<img class="backdrop" src={media.art} alt="" />{/if}
      <div class="art">{#if media.art}<img src={media.art} alt={media.album} draggable="false" />{:else}<Record seed={media.title + media.artist} />{/if}</div>
      <div class="info">
        <div class="names">
          <h3 title={media.title}>{media.title || t('untitled')}</h3>
          <p title={media.artist}>{media.artist}</p>
        </div>
        {#if media.durationMs > 0}
          <div class="progress">
            <div role="progressbar" aria-label={t('progress')} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round((position / media.durationMs) * 100)}><i style:width="{(position / media.durationMs) * 100}%"></i></div>
            <span>{trackTime(position)}</span><span>{trackTime(media.durationMs)}</span>
          </div>
        {/if}
        <div class="controls">
          <button type="button" aria-label={t('previous')} title={t('previous')} onclick={() => control('previous')}><SkipBack /></button>
          <button type="button" class="main" aria-label={t(media.playing ? 'pause' : 'play')} title={t(media.playing ? 'pause' : 'play')} onclick={() => control('playPause')}>{#if media.playing}<Pause />{:else}<Play />{/if}</button>
          <button type="button" aria-label={t('next')} title={t('next')} onclick={() => control('next')}><SkipForward /></button>
        </div>
      </div>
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
  .progress > div { grid-column: 1 / -1; height: 4px; border-radius: 2px; background: rgb(var(--text-rgb) / 0.18); overflow: hidden; }
  .progress i { display: block; height: 100%; border-radius: 2px; background: var(--text); }
  .controls { display: flex; align-items: center; gap: 6px; margin-left: -8px; }
  button { flex: none; display: grid; place-items: center; width: 34px; height: 34px; padding: 0; border: 0; border-radius: 50%; background: none; transition: background 0.15s, transform 0.15s var(--ease); }
  button :global(svg) { width: 18px; height: 18px; fill: currentColor; }
  button:hover { background: var(--hover); }
  button:active { transform: scale(0.92); }
  .main { background: var(--text); color: var(--bg); }
  .main:hover { background: var(--accent); color: var(--on-accent); }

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
</style>
