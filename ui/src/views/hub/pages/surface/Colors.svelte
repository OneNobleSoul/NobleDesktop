<script lang="ts">
  import ImageIcon from '@lucide/svelte/icons/image';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { formatNumber, local, translator } from '$lib/state/i18n.svelte';
  import type { Palette, Scheme } from '$lib/types';
  import ColorInput from '../../parts/ColorInput.svelte';
  import Note from '../../parts/Note.svelte';
  import Section from '../../parts/Section.svelte';
  import { pickFile } from '../../util/files';
  import { library, watchLooks } from '../looks/library.svelte';
  import { contrastProblems, paletteFrom, readable } from './color';
  import { colorsOfImage } from './extract';

  const t = translator({
    palette: ['Palette', 'Palette'],
    paletteHint: ['Szenen, Widgets und Begleiter richten sich danach.', 'Scenes, widgets and companion follow it.'],
    scheme: ['Helligkeit', 'Brightness'], dark: ['Dunkel', 'Dark'], light: ['Hell', 'Light'],
    accent: ['Akzent', 'Accent'], accent2: ['Zweiter Akzent', 'Second accent'], text: ['Text', 'Text'], muted: ['Nebentext', 'Secondary text'],
    surface: ['Flächen', 'Surfaces'], bg: ['Hintergrund', 'Background'],
    hard: ['Schwer zu lesen: {list}. Empfohlen sind 4,5 für Text und 3 für den Akzent.', 'Hard to read: {list}. Recommended are 4.5 for text and 3 for the accent.'],
    fix: ['Korrigieren', 'Fix it'],
    take: ['Farben übernehmen', 'Take colours from'],
    fromImage: ['Aus einem Bild', 'From a picture'], fromImageHint: ['Findet die wichtigsten Farben und baut daraus eine lesbare Palette.', 'Finds the main colours and builds a readable palette from them.'],
    fromWallpaper: ['Aus dem Hintergrund', 'From the wallpaper'],
    choose: ['Bild wählen', 'Choose picture'],
    fromLook: ['Aus einem Look', 'From a look'],
  });

  const palette = $derived(app.settings.appearance.palette);
  const wallpaper = $derived(app.settings.appearance.wallpaper);
  const problems = $derived(contrastProblems(palette));
  const list = $derived(problems.map((p) => `${t(p.id)} (${formatNumber(p.ratio, 1)})`).join(', '));
  const set = (next: Partial<Palette>) => patch({ appearance: { palette: next } });
  const slots = ['accent', 'accent2', 'text', 'muted', 'surface', 'bg'] as const;
  let busy = $state(false);

  $effect(watchLooks);

  const change = (scheme: Scheme) => scheme !== palette.scheme && set(paletteFrom(palette.accent, palette.accent2, scheme, palette.bg));

  async function fromPicture(path: string | null): Promise<void> {
    if (!path) return;
    busy = true;
    const found = await attempt(() => colorsOfImage(path));
    if (found) set(paletteFrom(found.accent, found.accent2, found.scheme, found.ground));
    busy = false;
  }
</script>

<Section title={t('palette')} hint={t('paletteHint')} id="palette">
  {#if problems.length}
    <Note tone="warn">
      {t('hard', { list })}
      {#snippet action()}<Button size="sm" onclick={() => set(readable($state.snapshot(palette)))}>{t('fix')}</Button>{/snippet}
    </Note>
  {/if}
  <div>
    <Field label={t('scheme')}>
      <Segmented label={t('scheme')} value={palette.scheme} options={[{ value: 'dark', label: t('dark') }, { value: 'light', label: t('light') }]} onchange={change} />
    </Field>
    {#each slots as slot (slot)}
      <Field label={t(slot)}><ColorInput label={t(slot)} value={palette[slot]} onchange={(hex) => set({ [slot]: hex })} /></Field>
    {/each}
  </div>
</Section>

<Section title={t('take')} id="extract">
  <div>
    <Field label={t('fromImage')} hint={t('fromImageHint')}>
      {#if wallpaper.kind === 'image' && wallpaper.path}<Button disabled={busy} onclick={() => void fromPicture(wallpaper.path)}>{t('fromWallpaper')}</Button>{/if}
      <Button disabled={busy} onclick={async () => fromPicture(await pickFile('image'))}><ImageIcon />{t('choose')}</Button>
    </Field>
    <Field label={t('fromLook')} stacked>
      <div class="looks">
        {#each library.looks as look (look.id)}
          {const p = $derived(look.appearance.palette)}
          <button type="button" aria-label={local(look.name)} title={local(look.name)} onclick={() => set($state.snapshot(p))} style:background={p.bg}>
            <i style:background={p.accent}></i><i style:background={p.accent2}></i><i style:background={p.text}></i>
          </button>
        {/each}
      </div>
    </Field>
  </div>
</Section>

<style>
  .looks { display: flex; flex-wrap: wrap; gap: 8px; }
  .looks button { display: flex; align-items: center; gap: 4px; height: 34px; padding: 0 10px; border: 0; border-radius: 17px; box-shadow: inset 0 0 0 1px var(--line); }
  .looks button:hover { box-shadow: inset 0 0 0 2px var(--accent); }
  i { width: 14px; height: 14px; border-radius: 7px; }
</style>
