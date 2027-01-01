<script lang="ts">
  // What a look brings along, in one glance.
  import { effectNames } from '$lib/effects';
  import { scenes } from '$lib/scenes';
  import { skins } from '$lib/companion/skins';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Appearance } from '$lib/types';
  import { fontNames, materialNames } from '../../names';

  interface Props { appearance: Appearance }
  let { appearance: a }: Props = $props();

  const t = translator({
    wallpaper: ['Hintergrund', 'Wallpaper'], image: ['Eigenes Bild', 'Own image'], video: ['Eigenes Video', 'Own video'], color: ['Einfarbig', 'Plain colour'],
    colors: ['Farben', 'Colours'], material: ['Material', 'Material'], font: ['Schrift', 'Font'], effect: ['Effekt', 'Effect'], companion: ['Begleiter', 'Companion'],
  });

  const wallpaper = $derived(a.wallpaper.kind === 'scene' ? local(scenes.find((s) => s.id === a.wallpaper.scene)?.name ?? a.wallpaper.scene) : t(a.wallpaper.kind));
  const skin = $derived(local(skins.find((s) => s.id === a.companion.skin)?.name ?? a.companion.skin));
</script>

<dl>
  <div><dt>{t('wallpaper')}</dt><dd>{wallpaper}</dd></div>
  <div><dt>{t('material')}</dt><dd>{local(materialNames[a.surface.material])}</dd></div>
  <div><dt>{t('font')}</dt><dd>{local(fontNames[a.surface.font])}</dd></div>
  <div><dt>{t('companion')}</dt><dd>{skin}</dd></div>
  {#if a.effects.kind !== 'none'}<div><dt>{t('effect')}</dt><dd>{local(effectNames[a.effects.kind])}</dd></div>{/if}
  <div>
    <dt>{t('colors')}</dt>
    <dd class="colors">{#each [a.palette.surface, a.palette.text, a.palette.accent, a.palette.accent2] as hex, i (i)}<i style:background={hex}></i>{/each}</dd>
  </div>
</dl>

<style>
  dl { display: flex; flex-wrap: wrap; gap: 14px 30px; margin: 2px 0 6px; }
  dt { font-size: 13px; color: var(--muted); }
  dd { margin: 1px 0 0; font-weight: 600; font-size: 15px; }
  .colors { display: flex; padding: 3px 0; }
  i { width: 18px; height: 18px; border-radius: 9px; box-shadow: 0 0 0 2px var(--bg), 0 0 0 3px var(--line); }
  i + i { margin-left: -4px; }
</style>
