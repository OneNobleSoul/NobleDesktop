<script lang="ts">
  // The words of a song. The current line stays at the same height and the text moves past it.
  import { translator } from '../../state/i18n.svelte';
  import type { Lyrics } from '../../media/lyrics.svelte';

  interface Props { lyrics: Lyrics; /** Index of the current line, -1 before the first one. */ line: number; onseek: (ms: number) => void }
  let { lyrics, line, onseek }: Props = $props();
  const t = translator({ label: ['Songtext', 'Lyrics'], pause: ['Ohne Gesang', 'Instrumental'] });

  let track = $state<HTMLElement>();
  let width = $state(0);
  /** Middle of the current line. Long lines take two rows, so it is measured. */
  let middle = $state(0);
  $effect(() => {
    void width;
    void lyrics;
    const row = track?.children[Math.max(0, line)];
    if (row instanceof HTMLElement) middle = row.offsetTop + row.offsetHeight / 2;
  });
</script>

{#if lyrics.lines.length}
  <div class="words" role="group" aria-label={t('label')} bind:clientWidth={width}>
    <div class="track" bind:this={track} style:transform="translateY(calc(var(--anchor) - {middle}px))">
      {#each lyrics.lines as { at, text }, i (i)}
        <button type="button" class={{ now: i === line, past: i < line, pause: !text }} aria-current={i === line ? 'true' : undefined} aria-label={text ? undefined : t('pause')} tabindex={i >= line && i < line + 3 ? 0 : -1} onclick={() => onseek(at)}>{text || '•••'}</button>
      {/each}
    </div>
  </div>
{:else}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="plain" role="region" aria-label={t('label')} tabindex="0">{lyrics.plain}</div>
{/if}

<style>
  .words, .plain { height: 100%; mask: linear-gradient(transparent, #000 18%, #000 74%, transparent); }
  .words { --anchor: 42cqh; overflow: hidden; }
  .track { position: relative; transition: transform 0.75s cubic-bezier(0.3, 0, 0.15, 1); }
  button { display: block; width: 100%; padding: 0.24em 0; border: 0; border-radius: 6px; background: none; color: var(--text); opacity: 0.5; font: 640 clamp(15px, 6cqw, 25px)/1.25 var(--font-display); letter-spacing: -0.012em; text-align: left; text-wrap: balance; transition: opacity 0.5s; }
  button:focus-visible { outline-offset: -2px; }
  .past { opacity: 0.32; }
  .now { opacity: 1; }
  button:hover { opacity: 0.85; }
  .pause { font-size: 13px; letter-spacing: 0.2em; }
  .pause.now { color: var(--accent); }
  /* Little more than the current line fits. */
  @container (max-height: 129px) {
    .words { --anchor: 50cqh; mask-image: linear-gradient(transparent, #000 14%, #000 86%, transparent); }
  }
  .plain { overflow-y: auto; padding: 8% 0 16%; white-space: pre-wrap; line-height: 1.6; color: var(--muted); user-select: text; }
</style>
