<script lang="ts">
  import { COLORS, readColor, writeColor, type Profile } from '$lib/games/crosshair';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { LocalText } from '$lib/types';
  import ColorInput from '../../parts/ColorInput.svelte';

  interface Props { profile: Profile; onchange: (profile: Profile) => void }
  let { profile, onchange }: Props = $props();
  const t = translator({ title: ['Farbe', 'Colour'], own: ['Eigene Farbe', 'Your own colour'] });
  const names: LocalText[] = [
    { de: 'Weiß', en: 'White' }, { de: 'Grün', en: 'Green' }, { de: 'Gelbgrün', en: 'Yellow green' }, { de: 'Grüngelb', en: 'Green yellow' },
    { de: 'Gelb', en: 'Yellow' }, { de: 'Cyan', en: 'Cyan' }, { de: 'Pink', en: 'Pink' }, { de: 'Rot', en: 'Red' },
  ];
  const color = $derived(readColor(profile));
</script>

<section aria-label={t('title')}>
  <h3>{t('title')}</h3>
  <div>
    {#each COLORS as hex, i (hex)}
      <button type="button" aria-pressed={color.index === i} aria-label={local(names[i]!)} title={local(names[i]!)} style:background={hex} onclick={() => onchange(writeColor(profile, i))}></button>
    {/each}
  </div>
  <div class="own">
    <span>{t('own')}</span>
    <ColorInput label={t('own')} value={color.hex} onchange={(hex) => onchange(writeColor(profile, hex))} />
  </div>
</section>

<style>
  section { display: grid; gap: 8px; padding-block: 16px 10px; }
  h3 { font-size: 15px; font-weight: 650; }
  div { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .own { justify-content: space-between; min-height: 32px; }
  span { color: var(--muted); }
  button { width: 26px; height: 26px; padding: 0; border: 0; border-radius: 50%; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.3); }
  button[aria-pressed='true'] { box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.3), 0 0 0 2px var(--surface), 0 0 0 4px var(--accent); }
  button:focus-visible { outline-offset: 5px; }
</style>
