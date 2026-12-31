<script lang="ts">
  import { effectNames } from '$lib/effects';
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { formatNumber, local, translator } from '$lib/state/i18n.svelte';
  import { EFFECTS, type Effects } from '$lib/types';
  import Pill from '../../parts/Pill.svelte';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';
  import { percent } from '../../util/format';
  import { open } from '../../state/hub.svelte';
  import Note from '../../parts/Note.svelte';
  import Button from '$lib/components/Button.svelte';

  const t = translator({
    show: ['Effekte zeigen', 'Show effects'],
    showHint: ['Sie liegen über allem und lassen jeden Klick durch.', 'They float above everything and let every click through.'],
    kind: ['Effekt', 'Effect'],
    intensity: ['Stärke', 'Intensity'],
    wind: ['Wind', 'Wind'], calm: ['still', 'calm'], left: ['{n} links', '{n} left'], right: ['{n} rechts', '{n} right'],
    weather: ['Dem Wetter folgen', 'Follow the weather'],
    weatherHint: ['Regnet es bei dir, regnet es auch auf dem Desktop.', 'When it rains outside, it rains on the desktop too.'],
    noWeather: ['Dafür braucht NobleDesktop einen Ort und Wetterdaten.', 'This needs a place and weather data.'],
    setUp: ['Einrichten', 'Set up'],
  });

  const e = $derived(app.settings.appearance.effects);
  const set = (effects: Partial<Effects>) => patch({ appearance: { effects } });
  const windText = (v: number) => (Math.abs(v) < 0.03 ? t('calm') : t(v < 0 ? 'left' : 'right', { n: formatNumber(Math.abs(v) * 10) }));
</script>

<Section title={t('kind')} id="effect">
  <div class="kinds" role="group" aria-label={t('kind')}>
    {#each EFFECTS as kind (kind)}<Pill pressed={e.kind === kind} onclick={() => set({ kind })}>{local(effectNames[kind])}</Pill>{/each}
  </div>
  <div>
    <Field label={t('intensity')}><Range label={t('intensity')} value={e.intensity} min={0} max={1} step={0.01} disabled={e.kind === 'none'} format={percent} oninput={(intensity) => set({ intensity })} /></Field>
    <Field label={t('wind')}><Range label={t('wind')} value={e.wind} min={-1} max={1} step={0.05} disabled={e.kind === 'none'} format={windText} oninput={(wind) => set({ wind })} /></Field>
    <Field label={t('weather')} hint={t('weatherHint')}><Toggle checked={e.followWeather} label={t('weather')} onchange={(followWeather) => set({ followWeather })} /></Field>
    <Field label={t('show')} hint={t('showHint')}><Toggle checked={app.settings.modules.effects} label={t('show')} onchange={(effects) => patch({ modules: { effects } })} /></Field>
  </div>
  {#if e.followWeather && !app.settings.weather.enabled}
    <Note>{t('noWeather')}{#snippet action()}<Button size="sm" onclick={() => open('settings', { tab: 'general', section: 'weather' })}>{t('setUp')}</Button>{/snippet}</Note>
  {/if}
</Section>

<style>
  .kinds { display: flex; flex-wrap: wrap; gap: 8px; }
</style>
