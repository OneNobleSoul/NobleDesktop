<script lang="ts">
  import Film from '@lucide/svelte/icons/film';
  import Music from '@lucide/svelte/icons/music';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { DownloadInfo } from '$lib/types';
  import { duration, heightName, qualityName } from './format';
  import { choices, converts, suggested } from './quality';
  import { downloads, reset, start } from './state.svelte';

  let { info }: { info: DownloadInfo } = $props();

  const t = translator({
    quality: ['Qualität', 'Quality'], best: ['Beste ({height})', 'Best ({height})'],
    compatible: ['Passend für Schnittprogramme', 'Ready for editing programs'],
    compatibleHint: ['Speichert eine MP4-Datei, die sich in jedem Schnittprogramm und auf fast jedem Gerät öffnen lässt.', 'Saves an MP4 file that opens in every editing program and on almost any device.'],
    converts: ['In dieser Qualität wird das Video nach dem Laden erst umgewandelt. Bei langen Videos kann das dauern.', 'In this quality the video is converted after the download. With long videos this can take a while.'],
    start: ['Herunterladen', 'Download'],
  });

  const ffmpeg = $derived(downloads.tools?.ffmpeg ?? true);
  const compatible = $derived(app.settings.downloads.compatible);
  const list = $derived(choices(info, ffmpeg));
  const choice = $derived(list.find((c) => c.quality === downloads.picked) ?? suggested(info, list, compatible));
  const options = $derived(list.map(({ quality, height }) => ({
    value: quality,
    label: height === 0 ? qualityName(quality) : quality === 'best' ? t('best', { height: heightName(height) }) : heightName(height),
  })));
  let starting = $state(false);

  async function begin(): Promise<void> {
    starting = true;
    if (await start(info, choice.quality)) reset();
    starting = false;
  }
</script>

<article aria-label={info.title}>
  <span class="kind" aria-hidden="true">{#if choice.quality === 'audio'}<Music />{:else}<Film />{/if}</span>
  <div class="about">
    <h2>{info.title || info.url}</h2>
    <p>
      {#if info.uploader}<strong>{info.uploader}</strong>{/if}
      {#if info.site}<span>{info.site}</span>{/if}
      {#if info.durationSec}<span>{duration(info.durationSec)}</span>{/if}
    </p>
  </div>
  {#if options.length > 1}
    <div class="choose">
      <Segmented value={choice.quality} {options} label={t('quality')} onchange={(quality) => (downloads.picked = quality)} />
      {#if choice.quality !== 'audio'}
        <Field label={t('compatible')} hint={t(converts(info, choice, compatible) ? 'converts' : 'compatibleHint')}>
          <Toggle checked={compatible} label={t('compatible')} onchange={(on) => patch({ downloads: { compatible: on } })} />
        </Field>
      {/if}
    </div>
  {/if}
  <Button variant="primary" disabled={starting} onclick={() => void begin()}>{t('start')}</Button>
</article>

<style>
  article { display: grid; grid-template-columns: 76px minmax(0, 1fr); gap: 18px 20px; padding: 22px; border-radius: var(--r-sheet); background: var(--hover); }
  .kind { display: grid; place-items: center; height: 76px; border-radius: var(--r-tile); background: rgb(var(--accent-rgb) / 0.16); color: var(--accent); }
  .kind :global(svg) { width: 34px; height: 34px; stroke-width: 1.5; }
  .about { display: grid; align-content: center; gap: 6px; }
  h2 { display: -webkit-box; font: 680 22px/1.25 var(--font-display); overflow: hidden; overflow-wrap: anywhere; line-clamp: 2; -webkit-line-clamp: 2; -webkit-box-orient: vertical; }
  p { display: flex; flex-wrap: wrap; gap: 2px 16px; color: var(--muted); font-variant-numeric: tabular-nums; }
  p strong { color: var(--text); font-weight: 600; }
  .choose { display: grid; justify-items: start; gap: 8px; grid-column: 2; }
  .choose > :global(.row) { width: min(100%, 660px); }
  article > :global(.btn) { grid-column: 2; justify-self: start; height: 42px; padding: 0 22px; font-size: 15px; }
</style>
