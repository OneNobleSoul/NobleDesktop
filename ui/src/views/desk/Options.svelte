<script lang="ts">
  // Options of the selected widget, placed beside it.
  import Copy from '@lucide/svelte/icons/copy';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { returnFocus } from '$lib/components/focus.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Select from '$lib/components/Select.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { MonitorInfo, Rect, WidgetInstance } from '$lib/types';
  import ConfigFields from '$lib/widgets/ConfigFields.svelte';
  import PlaceSearch from '$lib/widgets/parts/PlaceSearch.svelte';
  import { widgetDef, widgetName } from '$lib/widgets/registry';
  import type { Editor } from './editor.svelte';
  import { panelSpot } from './layout';

  interface Props { widget: WidgetInstance; rect: Rect; area: Rect; monitors: MonitorInfo[]; editor: Editor }
  let { widget, rect, area, monitors, editor }: Props = $props();
  const t = translator({
    close: ['Schließen', 'Close'],
    none: ['Dieses Widget hat keine Optionen.', 'This widget has no options.'],
    place: ['Ort', 'Place'],
    noPlace: ['Noch kein Ort gewählt', 'No place chosen yet'],
    unit: ['Temperatur', 'Temperature'],
    monitor: ['Bildschirm', 'Screen'],
    screen: ['Bildschirm {n}', 'Screen {n}'],
    duplicate: ['Duplizieren', 'Duplicate'],
  });
  returnFocus();
  const WIDTH = 360;
  const def = $derived(widgetDef(widget.kind));
  const weather = $derived(app.settings.weather);
  let height = $state(0);
  const spot = $derived(panelSpot(rect, { w: WIDTH, h: height }, area));
</script>

<section class="panel" tabindex="-1" {@attach (el) => el.focus({ preventScroll: true })} aria-label={local(widgetName(widget.kind))} bind:clientHeight={height} style:width="{WIDTH}px" style:left="{spot.x}px" style:top="{spot.y}px" style:max-height="{area.h - 32}px">
  <header>
    <h2>{local(widgetName(widget.kind))}</h2>
    <IconButton label={t('close')} onclick={() => (editor.panel = null)}><X /></IconButton>
  </header>
  {#if widget.kind === 'weather'}
    <Field label={t('place')} hint={weather.label || t('noPlace')} stacked><PlaceSearch /></Field>
    <Field label={t('unit')}>
      <Segmented label={t('unit')} value={weather.unit} options={[{ value: 'celsius', label: '°C' }, { value: 'fahrenheit', label: '°F' }]} onchange={(unit) => patch({ weather: { unit } })} />
    </Field>
  {/if}
  {#if def?.config.length}
    <ConfigFields fields={def.config} config={widget.config} onchange={(change) => editor.configure(widget.id, change)} />
  {:else}
    <p>{t('none')}</p>
  {/if}
  {#if monitors.length > 1}
    <Field label={t('monitor')}>
      <Select label={t('monitor')} value={String(widget.monitor)} options={monitors.map((m) => ({ value: String(m.index), label: t('screen', { n: m.index + 1 }) }))} onchange={(v) => editor.toMonitor(widget.id, Number(v))} />
    </Field>
  {/if}
  <footer><Button size="sm" onclick={() => editor.duplicate(widget.id)}><Copy />{t('duplicate')}</Button></footer>
</section>

<style>
  .panel { position: absolute; outline: none; z-index: 30; display: flex; flex-direction: column; padding: 16px 20px 18px; overflow-y: auto; border-radius: 18px; background: var(--surface); color: var(--text); box-shadow: 0 0 0 1px var(--line), 0 24px 60px rgb(0 0 0 / 0.4); }
  .panel > :global(*) { flex: none; }
  header { display: flex; align-items: center; justify-content: space-between; margin-right: -6px; }
  h2 { font: 650 19px/1.2 var(--font-display); }
  p { padding: 10px 0; color: var(--muted); }
  footer { padding-top: 10px; }
</style>
