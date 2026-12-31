<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import ImageOff from '@lucide/svelte/icons/image-off';
  import Shuffle from '@lucide/svelte/icons/shuffle';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { scenes } from '$lib/scenes';
  import { app } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Note } from '$lib/types';
  import SceneStill from '../../mini/SceneStill.svelte';
  import { pickFile } from '../../util/files';
  import { fileCover, otherSeed, parseCover, sceneCover } from './cover';

  interface Props { cover: string; color: string; onchange: (part: Partial<Note>) => void; onclose: () => void }
  let { cover, color, onchange, onclose }: Props = $props();

  const t = translator({
    label: ['Bild und Farbe', 'Picture and colour'], scenes: ['Bilder', 'Pictures'],
    other: ['Andere Variante', 'Another variant'], own: ['Eigenes Bild', 'Own picture'], remove: ['Bild entfernen', 'Remove picture'], close: ['Auswahl schließen', 'Close the selection'],
    color: ['Farbe', 'Colour'], none: ['Keine Farbe', 'No colour'], amber: ['Bernstein', 'Amber'], coral: ['Koralle', 'Coral'], violet: ['Violett', 'Violet'], blue: ['Blau', 'Blue'], green: ['Grün', 'Green'],
  });
  const colors = [['', 'none'], ['#e8b44c', 'amber'], ['#e2705a', 'coral'], ['#c56bd6', 'violet'], ['#5a8be2', 'blue'], ['#3fae86', 'green']] as const;
  const current = $derived(parseCover(cover));

  async function own(): Promise<void> {
    const path = await pickFile('image');
    if (path) onchange({ cover: fileCover(path) });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section aria-label={t('label')} onkeydown={(e) => e.key === 'Escape' && onclose()}>
  <div class="row">
    <div class="colors" role="group" aria-label={t('color')}>
      {#each colors as [value, name] (value)}
        <button type="button" aria-pressed={color === value} aria-label={t(name)} title={t(name)} style:--c={value || 'transparent'} onclick={() => onchange({ color: value })}></button>
      {/each}
    </div>
    <Button size="sm" onclick={() => void own()}><FolderOpen />{t('own')}</Button>
    {#if current?.kind === 'scene'}<Button size="sm" onclick={() => onchange({ cover: sceneCover(current.scene, otherSeed(current.seed)) })}><Shuffle />{t('other')}</Button>{/if}
    {#if cover}<Button size="sm" variant="ghost" onclick={() => onchange({ cover: '' })}><ImageOff />{t('remove')}</Button>{/if}
    <IconButton label={t('close')} size={28} class="close" onclick={onclose}><X /></IconButton>
  </div>
  <div class="grid" role="group" aria-label={t('scenes')}>
    {#each scenes as scene (scene.id)}
      <button type="button" aria-pressed={current?.kind === 'scene' && current.scene === scene.id} aria-label={local(scene.name)} title={local(scene.name)} onclick={() => onchange({ cover: sceneCover(scene.id, 1) })}>
        <SceneStill scene={scene.id} palette={app.settings.appearance.palette} seed={1} width={200} height={125} />
      </button>
    {/each}
  </div>
</section>

<style>
  section { display: grid; gap: 12px; padding: 14px; border-radius: var(--r-tile); background: var(--hover); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .row > :global(.close) { margin-left: auto; }
  .colors { display: flex; margin: 0 8px 0 -4px; }
  .colors button { width: 26px; height: 28px; padding: 0; border: 0; border-radius: 13px; background: radial-gradient(circle, var(--c) 7px, transparent 7.5px); }
  .colors button:first-child { background: radial-gradient(circle, transparent 5.5px, rgb(var(--text-rgb) / 0.4) 6px 7px, transparent 7.5px); }
  .colors button[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--text); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(84px, 1fr)); grid-auto-rows: max-content; gap: 8px; max-height: 214px; margin: -4px; padding: 4px; overflow-y: auto; }
  .grid button { aspect-ratio: 16 / 10; padding: 0; border: 0; border-radius: var(--r-small); background: var(--hover); overflow: hidden; transition: transform 0.2s var(--ease); }
  .grid button:hover { transform: scale(1.04); }
  .grid button[aria-pressed='true'] { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--accent); }
</style>
