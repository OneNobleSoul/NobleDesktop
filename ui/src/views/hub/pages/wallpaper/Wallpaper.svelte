<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Shuffle from '@lucide/svelte/icons/shuffle';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { DeepPartial } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Fit, Wallpaper, WallpaperKind } from '$lib/types';
  import Note from '../../parts/Note.svelte';
  import PerformanceRows from '../../parts/PerformanceRows.svelte';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';
  import StylePage from '../../parts/StylePage.svelte';
  import { open } from '../../state/hub.svelte';
  import { fileName, pickFile } from '../../util/files';
  import { percent, pixels, times } from '../../util/format';
  import SceneGallery from './SceneGallery.svelte';

  const t = translator({
    title: ['Hintergrund', 'Wallpaper'],
    lead: ['Szenen werden live gezeichnet und nehmen die Farben deines Looks an.', 'Scenes are drawn live and take on the colours of your look.'],
    kind: ['Art', 'Kind'], scene: ['Szene', 'Scene'], image: ['Bild', 'Image'], video: ['Video', 'Video'], color: ['Farbe', 'Colour'],
    source: ['Quelle', 'Source'],
    file: ['Datei', 'File'], noFile: ['Noch keine Datei gewählt', 'No file chosen yet'], choose: ['Datei wählen', 'Choose file'],
    fit: ['Anpassung', 'Fit'], cover: ['Füllen', 'Fill'], contain: ['Einpassen', 'Fit'], stretch: ['Strecken', 'Stretch'], center: ['Mitte', 'Centre'],
    colorText: ['Der Desktop zeigt die Hintergrundfarbe deiner Palette.', 'The desktop shows the background colour of your palette.'],
    toPalette: ['Farbe ändern', 'Change colour'],
    mood: ['Stimmung', 'Mood'],
    speed: ['Tempo', 'Speed'], dim: ['Abdunkeln', 'Dim'], dimHint: ['Hilft, wenn Symbole schlecht zu lesen sind.', 'Helps when icons are hard to read.'], blur: ['Weichzeichnen', 'Blur'],
    seed: ['Variante', 'Variation'], seedHint: ['Dieselbe Szene, neu gewürfelt.', 'The same scene, rolled anew.'], shuffle: ['Würfeln', 'Shuffle'],
    parallax: ['Auf die Maus reagieren', 'React to the mouse'], parallaxHint: ['Die Szene verschiebt sich leicht mit dem Zeiger.', 'The scene shifts slightly with the pointer.'],
    performance: ['Leistung', 'Performance'],
  });

  const w = $derived(app.settings.appearance.wallpaper);
  const set = (wallpaper: DeepPartial<Wallpaper>) => patch({ appearance: { wallpaper } });
  const kinds: WallpaperKind[] = ['scene', 'image', 'video', 'color'];
  const fits: Fit[] = ['cover', 'contain', 'stretch', 'center'];

  async function choose(kind: 'image' | 'video'): Promise<void> {
    const path = await pickFile(kind);
    if (path) set({ kind, path });
  }
  function change(kind: WallpaperKind): void {
    // A path belongs to one kind, a video is no image.
    set(kind === 'scene' || kind === 'color' || kind === w.kind ? { kind } : { kind, path: '' });
  }
</script>

<StylePage title={t('title')} lead={t('lead')} module="wallpaper">
  <Section title={t('source')} id="source">
    {#snippet aside()}<Segmented label={t('kind')} value={w.kind} options={kinds.map((k) => ({ value: k, label: t(k) }))} onchange={change} />{/snippet}
    {#if w.kind === 'scene'}
      <SceneGallery />
    {:else if w.kind === 'color'}
      <Note>{t('colorText')}{#snippet action()}<Button size="sm" onclick={() => open('surface', { tab: 'colors' })}>{t('toPalette')}</Button>{/snippet}</Note>
    {:else}
      {const kind = $derived(w.kind)}
      <div>
        <Field label={t('file')} hint={w.path ? fileName(w.path) : t('noFile')}>
          <Button variant={w.path ? 'soft' : 'primary'} onclick={() => void choose(kind)}><FolderOpen />{t('choose')}</Button>
        </Field>
        <Field label={t('fit')}><Segmented label={t('fit')} value={w.fit} options={fits.map((f) => ({ value: f, label: t(f) }))} onchange={(fit) => set({ fit })} /></Field>
      </div>
    {/if}
  </Section>

  {#if w.kind !== 'color'}
    <Section title={t('mood')} id="mood">
      <div>
        {#if w.kind === 'scene'}
          <Field label={t('seed')} hint={t('seedHint')}><Button onclick={() => set({ seed: 1 + Math.floor(Math.random() * 9999) })}><Shuffle />{t('shuffle')}</Button></Field>
          <Field label={t('parallax')} hint={t('parallaxHint')}><Toggle checked={w.parallax} label={t('parallax')} onchange={(parallax) => set({ parallax })} /></Field>
        {/if}
        {#if w.kind !== 'image'}
          <Field label={t('speed')}><Range label={t('speed')} value={w.speed} min={0} max={3} step={0.05} format={times} oninput={(speed) => set({ speed })} /></Field>
        {/if}
        <Field label={t('dim')} hint={t('dimHint')}><Range label={t('dim')} value={w.dim} min={0} max={0.9} step={0.01} format={percent} oninput={(dim) => set({ dim })} /></Field>
        <Field label={t('blur')}><Range label={t('blur')} value={w.blur} min={0} max={60} format={pixels} oninput={(blur) => set({ blur })} /></Field>
      </div>
    </Section>
  {/if}

  <Section title={t('performance')} id="performance"><PerformanceRows /></Section>
</StylePage>
