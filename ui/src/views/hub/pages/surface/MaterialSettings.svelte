<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Glass from '$lib/glass/Glass.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { themeVars } from '$lib/theme';
  import { MATERIALS, type FontFamily } from '$lib/types';
  import WallpaperFill from '../../mini/WallpaperFill.svelte';
  import { fontNames, materialNames } from '../../names';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';
  import { percent, pixels } from '../../util/format';

  const t = translator({
    material: ['Flächen', 'Surfaces'],
    shape: ['Form', 'Shape'],
    radius: ['Rundung', 'Corner radius'],
    opacity: ['Deckkraft', 'Opacity'],
    opacityHint: ['Mehr Deckkraft macht Text leichter lesbar.', 'More opacity makes text easier to read.'],
    font: ['Schrift', 'Font'],
    sample: ['Guten Morgen', 'Good morning'],
  });

  const a = $derived(app.settings.appearance);
  const fonts = Object.keys(fontNames) as FontFamily[];
  const family = (font: FontFamily) => themeVars({ ...a, surface: { ...a.surface, font } })['--font-display'];
</script>

<Section title={t('material')} id="material">
  <div class="samples" role="group" aria-label={t('material')}>
    {#each MATERIALS as m (m)}
      <button type="button" class="sample" aria-pressed={a.surface.material === m} onclick={() => patch({ appearance: { surface: { material: m } } })}>
        <span class="ground">
          <WallpaperFill wallpaper={{ ...a.wallpaper, dim: 0, blur: 0 }} palette={a.palette} width={200} height={112} />
          <span class="piece"><Glass material={m} radius={Math.min(a.surface.radius, 16)}><b>Aa</b></Glass></span>
        </span>
        {local(materialNames[m])}
      </button>
    {/each}
  </div>
</Section>

<Section title={t('shape')} id="shape">
  <div>
    <Field label={t('radius')}><Range label={t('radius')} value={a.surface.radius} min={0} max={40} format={pixels} oninput={(radius) => patch({ appearance: { surface: { radius } } })} /></Field>
    <Field label={t('opacity')} hint={t('opacityHint')}><Range label={t('opacity')} value={a.surface.opacity} min={0} max={1} step={0.01} format={percent} oninput={(opacity) => patch({ appearance: { surface: { opacity } } })} /></Field>
  </div>
</Section>

<Section title={t('font')} id="font">
  <div class="fonts" role="group" aria-label={t('font')}>
    {#each fonts as font (font)}
      <button type="button" aria-pressed={a.surface.font === font} onclick={() => patch({ appearance: { surface: { font } } })}>
        <strong style:font-family={family(font)}>{t('sample')} <span>14:07</span></strong>
        {local(fontNames[font])}
      </button>
    {/each}
  </div>
</Section>

<style>
  .samples { display: grid; grid-template-columns: repeat(auto-fill, minmax(130px, 1fr)); gap: 16px 14px; }
  .sample { display: grid; gap: 7px; padding: 0; border: 0; border-radius: var(--r-tile); background: transparent; text-align: left; font-size: 13.5px; font-weight: 550; }
  .ground { position: relative; display: block; aspect-ratio: 16 / 10; border-radius: var(--r-tile); overflow: hidden; }
  .piece { position: absolute; inset: 18% 16%; display: grid; }
  .piece :global(.glass) { display: grid; height: 100%; }
  b { display: grid; place-items: center; height: 100%; font: 700 20px/1 var(--font-display); }
  .sample[aria-pressed='true'] { font-weight: 700; }
  .sample[aria-pressed='true'] .ground { box-shadow: 0 0 0 3px var(--surface), 0 0 0 6px var(--accent); }
  .fonts { display: grid; }
  .fonts button { display: flex; align-items: baseline; justify-content: space-between; gap: 16px; padding: 12px 14px; margin: 0 -14px; border: 0; border-radius: var(--r-tile); background: transparent; color: var(--muted); text-align: left; }
  .fonts strong { font-size: 24px; font-weight: 600; color: var(--text); white-space: nowrap; }
  .fonts strong span { font-weight: 400; opacity: 0.7; margin-left: 8px; }
  .fonts button:hover { background: var(--hover); }
  .fonts button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.16); color: var(--text); }
</style>
