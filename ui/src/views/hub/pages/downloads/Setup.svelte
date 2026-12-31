<script lang="ts">
  // Shown until yt-dlp is there.
  import Download from '@lucide/svelte/icons/download';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { checkTools, downloads, install } from './state.svelte';

  const PROJECT = 'https://github.com/yt-dlp/yt-dlp/wiki/Installation';

  const t = translator({
    title: ['Einmal einrichten', 'Set up once'],
    text: ['Das Herunterladen übernimmt yt-dlp, ein kostenloses Programm, das du einmal installierst. ffmpeg kommt gleich mit, es setzt Bild und Ton zusammen.', 'yt-dlp does the downloading, a free program that you install once. It brings ffmpeg along, which puts picture and sound together.'],
    install: ['Jetzt einrichten', 'Set up now'], installs: ['Installiert yt-dlp und ffmpeg', 'Installs yt-dlp and ffmpeg'], again: ['Nochmal prüfen', 'Check again'],
    running: ['Die Installation läuft in einem eigenen Fenster. Sobald es zu ist, geht es hier weiter.', 'The installation runs in a window of its own. Once it is closed, you can go on here.'],
    noWinget: ['Auf diesem PC fehlt winget, mit dem Windows Programme installiert. Hol dir „App-Installer“ aus dem Microsoft Store oder installier yt-dlp so, wie es auf der Projektseite steht.', 'This PC does not have winget, which Windows installs programs with. Get “App Installer” from the Microsoft Store, or install yt-dlp the way its project page describes.'],
    project: ['Projektseite öffnen', 'Open the project page'],
  });
  const hasWinget = $derived(downloads.tools?.winget);
</script>

<section aria-labelledby="setup">
  <Download />
  <h2 id="setup">{t('title')}</h2>
  <p>{t('text')}</p>
  {#if !hasWinget}<p>{t('noWinget')}</p>{/if}
  <div role="status">{#if downloads.installing}{t('running')}{/if}</div>
  {#if !downloads.installing}
    <div class="actions">
      {#if hasWinget}
        <Button variant="primary" onclick={() => void install()}>{t('install')}</Button>
      {:else}
        <Button variant="primary" onclick={() => void attempt(() => call('open_url', { url: PROJECT }))}>{t('project')}</Button>
      {/if}
      <Button variant="ghost" onclick={() => void checkTools()}>{t('again')}</Button>
    </div>
    {#if hasWinget}<small>{t('installs')}</small>{/if}
  {/if}
</section>

<style>
  section { display: grid; justify-items: center; gap: 12px; padding: 48px 28px; border-radius: var(--r-sheet); background: rgb(var(--accent-rgb) / 0.08); text-align: center; }
  section > :global(svg) { width: 38px; height: 38px; stroke-width: 1.5; color: var(--accent); }
  h2 { font: 680 24px/1.2 var(--font-display); }
  p { max-width: 58ch; font-size: 15px; text-wrap: pretty; }
  [role='status'] { max-width: 58ch; font-weight: 600; }
  [role='status']:empty { display: none; }
  .actions { display: flex; gap: 8px; margin-top: 6px; }
  small { color: var(--muted); font-size: 13px; }
</style>
