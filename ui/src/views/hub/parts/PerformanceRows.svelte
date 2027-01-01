<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { percent } from '../util/format';

  const t = translator({
    fps: ['Bilder pro Sekunde', 'Frames per second'],
    fpsHint: ['Weniger spart Strom, 30 reicht für alle Szenen.', 'Less saves power, 30 is enough for every scene.'],
    scale: ['Auflösung', 'Resolution'],
    scaleHint: ['Unter 100 % wird weicher gezeichnet und die Grafikkarte entlastet.', 'Below 100% draws softer and relieves the graphics card.'],
    fullscreen: ['Anhalten bei Vollbild', 'Pause in fullscreen'],
    fullscreenHint: ['Spiele und Filme bekommen die volle Leistung.', 'Games and films get the full power.'],
    battery: ['Anhalten im Akkubetrieb', 'Pause on battery'],
    covered: ['Anhalten, wenn verdeckt', 'Pause when covered'],
    coveredHint: ['Sobald ein maximiertes Fenster den Desktop verdeckt.', 'As soon as a maximised window covers the desktop.'],
  });

  const p = $derived(app.settings.performance);
  const nearest = (options: number[], value: number) => String(options.reduce((a, b) => (Math.abs(b - value) < Math.abs(a - value) ? b : a)));
  const rates = [15, 24, 30, 60];
  const scales = [0.5, 0.75, 1];
</script>

<div>
  <Field label={t('fps')} hint={t('fpsHint')}>
    <Segmented label={t('fps')} value={nearest(rates, p.wallpaperFps)} options={rates.map((r) => ({ value: String(r), label: String(r) }))} onchange={(v) => patch({ performance: { wallpaperFps: Number(v) } })} />
  </Field>
  <Field label={t('scale')} hint={t('scaleHint')}>
    <Segmented label={t('scale')} value={nearest(scales, p.renderScale)} options={scales.map((s) => ({ value: String(s), label: percent(s) }))} onchange={(v) => patch({ performance: { renderScale: Number(v) } })} />
  </Field>
  <Field label={t('fullscreen')} hint={t('fullscreenHint')}>
    <Toggle checked={p.pauseOnFullscreen} label={t('fullscreen')} onchange={(pauseOnFullscreen) => patch({ performance: { pauseOnFullscreen } })} />
  </Field>
  <Field label={t('covered')} hint={t('coveredHint')}>
    <Toggle checked={p.pauseWhenCovered} label={t('covered')} onchange={(pauseWhenCovered) => patch({ performance: { pauseWhenCovered } })} />
  </Field>
  <Field label={t('battery')}>
    <Toggle checked={p.pauseOnBattery} label={t('battery')} onchange={(pauseOnBattery) => patch({ performance: { pauseOnBattery } })} />
  </Field>
</div>
