<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';
  import type { NightMode, Settings } from '$lib/types';
  import WallpaperFill from '../../mini/WallpaperFill.svelte';
  import Note from '../../parts/Note.svelte';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';
  import TimeInput from '../../parts/TimeInput.svelte';
  import { open } from '../../state/hub.svelte';
  import { kelvinToRgb } from './kelvin';

  const t = translator({
    title: ['Wärmeres Bild am Abend', 'Warmer screen in the evening'],
    on: ['Nachtlicht', 'Night light'], onHint: ['Nimmt Blau aus dem ganzen Bildschirm, auch in anderen Programmen.', 'Takes blue out of the whole screen, in other programs too.'],
    mode: ['Einschalten', 'Switch on'], manual: ['Sofort', 'Now'], schedule: ['Nach Uhrzeit', 'By time'], sun: ['Bei Sonnenuntergang', 'At sunset'],
    warmth: ['Farbtemperatur', 'Colour temperature'],
    time: ['Zeitraum', 'Period'], from: ['Von', 'From'], to: ['Bis', 'To'], until: ['bis', 'to'],
    place: ['Den Sonnenuntergang berechnet NobleDesktop auf deinem PC. Dafür fehlt noch dein Ort.', 'NobleDesktop calculates sunset on your PC. It still needs your place.'],
    setPlace: ['Ort festlegen', 'Set place'],
    before: ['Tag', 'Day'], after: ['Nacht', 'Night'],
    windows: ['Schalte das Nachtlicht von Windows aus, sonst addieren sich beide.', 'Switch off the night light of Windows, otherwise both add up.'],
  });

  let width = $state(0);
  const look = $derived(app.settings.appearance);
  const n = $derived(app.settings.nightLight);
  const set = (nightLight: Partial<Settings['nightLight']>) => patch({ nightLight });
  const toggle = (enabled: boolean) => patch({ nightLight: { enabled }, ...(enabled ? { modules: { nightLight: true } } : {}) });
  const active = $derived(n.enabled && app.settings.modules.nightLight);
  const modes: NightMode[] = ['manual', 'schedule', 'sun'];
  const noPlace = $derived(app.settings.weather.lat === 0 && app.settings.weather.lon === 0);
  const warm = $derived(kelvinToRgb(n.temperature).map((v) => Math.round(v * 255)).join(' '));
</script>

<Section title={t('title')} id="nightlight">
  <div class="sample" aria-hidden="true" bind:clientWidth={width}>
    <WallpaperFill wallpaper={look.wallpaper} palette={look.palette} {width} height={170} zoom={0.4} />
    <i style:background="rgb({warm})"></i>
    <span>{t('before')}</span><span>{t('after')}</span>
  </div>
  <div>
    <Field label={t('on')} hint={t('onHint')}><Toggle checked={active} label={t('on')} onchange={toggle} /></Field>
    <Field label={t('mode')}><Segmented label={t('mode')} value={n.mode} options={modes.map((id) => ({ value: id, label: t(id) }))} onchange={(mode) => set({ mode })} /></Field>
    {#if n.mode === 'schedule'}
      <Field label={t('time')}>
        <TimeInput label={t('from')} value={n.from} onchange={(from) => set({ from })} />{t('until')}<TimeInput label={t('to')} value={n.to} onchange={(to) => set({ to })} />
      </Field>
    {/if}
    <Field label={t('warmth')}><Range label={t('warmth')} value={n.temperature} min={1900} max={6500} step={100} format={(v) => `${formatNumber(v)} K`} oninput={(temperature) => set({ temperature })} /></Field>
  </div>
  {#if n.mode === 'sun' && noPlace}
    <Note tone="warn">{t('place')}{#snippet action()}<Button size="sm" onclick={() => open('settings', { tab: 'general', section: 'weather' })}>{t('setPlace')}</Button>{/snippet}</Note>
  {/if}
  <p>{t('windows')}</p>
</Section>

<style>
  .sample { position: relative; display: grid; grid-template-columns: 1fr 1fr; align-items: end; height: 170px; border-radius: var(--r-tile); overflow: hidden; isolation: isolate; }
  /* The night light scales the colour channels of the screen, which is what multiply does. */
  i { position: absolute; inset: 0 0 0 50%; mix-blend-mode: multiply; }
  .sample span { position: relative; justify-self: start; margin: 12px; padding: 4px 11px; border-radius: 8px; background: var(--surface); font-weight: 600; font-size: 13px; }
  p { color: var(--muted); font-size: 13px; }
</style>
