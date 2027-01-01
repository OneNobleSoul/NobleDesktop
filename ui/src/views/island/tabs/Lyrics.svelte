<script lang="ts">
  // The song text. It moves along by itself, a click on a line jumps there.
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Song } from '$lib/media/player.svelte';

  let { song }: { song: Song } = $props();
  const t = translator({
    offer: ['Mitlesen, was gesungen wird? Dafür gehen Titel, Interpret, Album und Länge an lrclib.net.', 'Read along with the singer? This sends title, artist, album and length to lrclib.net.'],
    enable: ['Songtexte einschalten', 'Switch lyrics on'],
    loading: ['Der Songtext wird gesucht.', 'Looking for the lyrics.'],
    none: ['Zu diesem Lied gibt es keinen Songtext.', 'There are no lyrics for this song.'],
    error: ['lrclib.net antwortet gerade nicht.', 'lrclib.net does not answer right now.'],
    label: ['Songtext', 'Lyrics'],
    break: ['Ohne Gesang', 'Instrumental'],
  });
  const lyrics = $derived(song.lyrics);

  let track = $state<HTMLElement>();
  /** Middle of the current line. Long lines take two rows, so it has to be measured. */
  let middle = $state(0);
  $effect(() => {
    void lyrics.lines;
    const line = track?.children[Math.max(0, song.line)];
    if (line instanceof HTMLElement) middle = line.offsetTop + line.offsetHeight / 2;
  });
</script>

{#if lyrics.status === 'off'}
  <div class="offer">
    <p>{t('offer')}</p>
    <Button onclick={() => patch({ modules: { lyrics: true } })}>{t('enable')}</Button>
  </div>
{:else if lyrics.lines.length}
  <!-- The line that is sung stays in the middle. -->
  <div class="lyrics" role="group" aria-label={t('label')}>
    <div class="track" bind:this={track} style:transform="translateY(calc(50cqh - {middle}px))">
      {#each lyrics.lines as line, i (i)}
        <button type="button" class={{ now: i === song.line }} aria-current={i === song.line} tabindex={Math.abs(i - song.line) < 2 ? 0 : -1} onclick={() => void attempt(() => song.seek(line.at))}>{#if line.text.trim()}{line.text}{:else}<span aria-label={t('break')}>···</span>{/if}</button>
      {/each}
    </div>
  </div>
{:else if lyrics.plain}
  <pre class="selectable">{lyrics.plain}</pre>
{:else if lyrics.status !== 'idle'}
  <p class="state">{t(lyrics.status === 'loading' ? 'loading' : lyrics.status === 'error' ? 'error' : 'none')}</p>
{/if}

<style>
  .offer { display: flex; align-items: center; gap: 16px; height: 100%; color: var(--muted); font-size: 13px; }
  .offer p { flex: 1; text-wrap: pretty; }
  .offer > :global(button) { flex: none; }
  .lyrics { height: 100%; overflow: hidden; mask-image: linear-gradient(transparent, #000 30%, #000 70%, transparent); }
  .track { position: relative; transition: transform 0.45s var(--ease); }
  .track button { display: block; width: 100%; padding: 4px 0; border: 0; background: none; color: var(--muted); font-size: 16px; font-weight: 600; line-height: 1.25; text-align: left; text-wrap: balance; transition: color 0.3s; }
  .track button:hover, .track .now { color: var(--text); }
  pre { height: 100%; margin: 0; overflow-y: auto; font: inherit; font-size: 13.5px; white-space: pre-wrap; color: var(--muted); }
  .state { display: grid; align-content: center; height: 100%; font-size: 13px; color: var(--muted); }
</style>
